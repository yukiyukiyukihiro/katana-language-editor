use super::{
    TestResult,
    capture::{Capture, same_projection},
    fixture::{A_SLOT, B_SLOT, Fixture, TEXT_END},
    root::{RootSession, shift_left},
};
use egui::{Event, ImeEvent, Key, Modifiers};
use katana_language_editor::editing::ByteSelection;
use katana_ui_core::{
    atom::TextAreaEvent, egui::text_command_surface::EguiTextCommandSurfaceHostRootRecord,
    text_surface::TextSurfaceEvent,
};
use kle_storybook_host::{
    ActiveDocumentView, DocumentState, WorkspaceEffectOutcome, WorkspaceRejection,
};

pub(super) const PREEDIT: &str = "\u{304b}\u{306a}";
pub(super) const COMMIT: &str = "\u{5165}\u{529b}";
const FIRST_EDIT: &str = "x";
const SECOND_EDIT: &str = "y";

pub(super) fn prepared() -> TestResult<(Fixture, RootSession)> {
    let mut fixture = Fixture::new(false)?;
    assert!(
        fixture
            .hosts
            .iter()
            .all(|host| host.state().text.len() == TEXT_END)
    );
    let mut root = fixture.session()?;
    for slot in [B_SLOT, A_SLOT] {
        fixture.select(slot)?;
        root.synchronize(&mut fixture.provider)?;
        root.focus()?;
        edit(&mut fixture, &mut root, Event::Text(FIRST_EDIT.into()))?;
        edit(&mut fixture, &mut root, Event::Text(SECOND_EDIT.into()))?;
        edit(&mut fixture, &mut root, undo())?;
        root.send(shift_left())?;
        root.synchronize(&mut fixture.provider)?;
        let state = fixture.hosts[slot].state();
        assert!(state.dirty);
        assert_eq!(state.undo_len, 1);
        assert_eq!(state.redo_len, 1);
        assert_ne!(state.selection.anchor(), state.selection.focus());
    }
    Ok((fixture, root))
}

fn edit(fixture: &mut Fixture, root: &mut RootSession, event: Event) -> TestResult {
    fixture.provider.effect_log()?.drain();
    let delivery = root.send(vec![event]);
    let outcomes = fixture.provider.effect_log()?.drain();
    if let Err(error) = delivery {
        return Err(format!("input delivery failed: {error}; host outcomes={outcomes:?}").into());
    }
    assert!(
        matches!(outcomes.as_slice(), [WorkspaceEffectOutcome::Applied]),
        "{outcomes:?}"
    );
    root.synchronize(&mut fixture.provider)
}

fn undo() -> Event {
    Event::Key {
        key: Key::Z,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers {
            command: true,
            ..Default::default()
        },
    }
}

pub(super) fn preedit(
    fixture: &Fixture,
    root: &mut RootSession,
) -> TestResult<EguiTextCommandSurfaceHostRootRecord> {
    let before = Capture::new(fixture)?;
    root.delivery.text.clear();
    let record = root
        .queue(vec![Event::Ime(ImeEvent::Preedit {
            text: PREEDIT.into(),
            active_range_chars: None,
        })])?
        .record()
        .clone();
    root.delivery.consume()?;
    assert_eq!(record.identity(), root.identity()?);
    assert!(
        root.delivery.text.iter().any(|event| matches!(event,
        TextSurfaceEvent::TextArea(TextAreaEvent::ImeComposition(value))
            if value.preedit == PREEDIT)),
        "preedit must reach the real root"
    );
    before.unchanged(fixture)?;
    Ok(record)
}

pub(super) fn idle(root: &mut RootSession) -> TestResult<EguiTextCommandSurfaceHostRootRecord> {
    let record = root.queue(Vec::new())?.record().clone();
    root.delivery.consume()?;
    Ok(record)
}

pub(super) fn delayed(
    fixture: &Fixture,
    root: &mut RootSession,
    installed: &EguiTextCommandSurfaceHostRootRecord,
) -> TestResult {
    let before = Capture::new(fixture)?;
    fixture.provider.effect_log()?.drain();
    root.delivery.text.clear();
    /* WHY: 切替後に再focusや取消を注入すると、本来検出したい旧compositionの漏出を隠す。 */
    let record = root
        .queue(vec![Event::Ime(ImeEvent::Commit(COMMIT.into()))])?
        .record()
        .clone();
    root.delivery.consume()?;
    same_projection(installed, &record);
    assert_delayed_outcomes(fixture)?;
    before.unchanged(fixture)?;
    assert!(
        !root.delivery.text.iter().any(is_commit_or_change),
        "old Commit reached new binding: {:?}; record={record:?}",
        root.delivery.text
    );
    Ok(())
}

fn assert_delayed_outcomes(fixture: &Fixture) -> TestResult {
    let outcomes = fixture.provider.effect_log()?.drain();
    let text_binding = matches!(
        fixture.owner.borrow().view().active,
        ActiveDocumentView::Text { .. }
    );
    assert!(
        outcomes.iter().all(|outcome| match outcome {
            WorkspaceEffectOutcome::Applied => text_binding,
            WorkspaceEffectOutcome::Rejected(WorkspaceRejection::NonText) => !text_binding,
            _ => false,
        }),
        "unexpected handler failure: {outcomes:?}"
    );
    Ok(())
}

fn is_commit_or_change(event: &TextSurfaceEvent) -> bool {
    matches!(
        event,
        TextSurfaceEvent::TextArea(TextAreaEvent::ImeCommit(_) | TextAreaEvent::Change(_))
    )
}

pub(super) fn active(fixture: &Fixture) -> TestResult<DocumentState> {
    match fixture.owner.borrow().view().active {
        ActiveDocumentView::Text { state, .. } => Ok(state),
        other => Err(format!("expected Text, got {other:?}").into()),
    }
}

pub(super) fn current_commit(fixture: &Fixture, root: &mut RootSession) -> TestResult {
    let before = active(fixture)?;
    let disk = fixture.disk()?;
    let record = preedit(fixture, root)?;
    root.delivery.text.clear();
    fixture.provider.effect_log()?.drain();
    let committed = root
        .queue(vec![Event::Ime(ImeEvent::Commit(COMMIT.into()))])?
        .record()
        .clone();
    root.delivery.consume()?;
    same_projection(&record, &committed);
    assert!(matches!(
        fixture.provider.effect_log()?.drain().as_slice(),
        [WorkspaceEffectOutcome::Applied]
    ));
    assert!(root.delivery.text.iter().any(|event| matches!(event,
        TextSurfaceEvent::TextArea(TextAreaEvent::ImeCommit(value)) if value == COMMIT)));
    assert_inserted(&before, &active(fixture)?);
    assert_eq!(fixture.disk()?, disk);
    Ok(())
}

fn assert_inserted(before: &DocumentState, after: &DocumentState) {
    let mut expected = before.clone();
    let selection = before.selection;
    let start = selection.anchor().min(selection.focus());
    let end = selection.anchor().max(selection.focus());
    expected.text.replace_range(start..end, COMMIT);
    expected.selection = ByteSelection::new(start + COMMIT.len(), start + COMMIT.len());
    expected.revision += 1;
    expected.undo_len += 1;
    expected.redo_len = 0;
    expected.dirty = true;
    assert_eq!(after, &expected);
}
