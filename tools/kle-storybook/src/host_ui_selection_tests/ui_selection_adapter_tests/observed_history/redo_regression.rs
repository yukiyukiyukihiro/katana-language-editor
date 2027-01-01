use super::*;
use fixture::Fixture;

fn edit(
    direct: &mut DirectDocumentHistory,
    previous: &DocumentSnapshot,
    text: &str,
) -> Result<DocumentSnapshot, katana_language_editor::editing::EditingError> {
    direct.apply(
        previous,
        EditTransaction::new(previous, text, ByteSelection::new(text.len(), text.len()))?,
    )
}

fn migrate_with_redo(fixture: &Fixture) -> TestResult<(ObservedDocumentHistory, DocumentSnapshot)> {
    let initial = DocumentSnapshot::new("a", ByteSelection::new(1, 1), 0, false)?;
    let mut direct = DirectDocumentHistory::new();
    let first = edit(&mut direct, &initial, fixture.initial.text())?;
    let first = first.with_selection(ByteSelection::new(0, 0))?;
    let second = edit(&mut direct, &first, "seedx")?;
    let live = direct
        .undo(&second)?
        .with_selection(fixture.initial.selection())?;
    let mut observed = ObservedDocumentHistory::from_direct(
        direct,
        &live,
        fixture.binding,
        fixture.initial_ui.clone(),
    )?;
    observed.observe_before(START, &live, fixture.binding, fixture.initial_ui.clone())?;
    Ok((observed, live))
}

#[test]
fn component_redo_then_undo_restores_the_real_selection_observed_at_migration() -> TestResult {
    let fixture = Fixture::new()?;
    let (mut history, mut live) = migrate_with_redo(&fixture)?;
    for _ in 0..3 {
        let redo = history.plan_redo(&live, fixture.binding)?;
        assert_eq!(redo.result().text(), "seedx");
        let undo = redo.candidate().plan_undo(redo.result(), fixture.binding)?;
        assert_eq!(undo.result().text(), fixture.initial.text());
        assert_eq!(undo.result().selection(), fixture.initial.selection());
        assert_eq!(undo.ui_restore(), Some(&fixture.initial_ui));
        let (next, _, result, _) = undo.into_parts();
        history = next;
        live = result;
    }
    Ok(())
}

#[test]
fn component_observing_a_direct_redo_target_does_not_add_a_phantom_undo() -> TestResult {
    let mut fixture = Fixture::new()?;
    let (history, live) = migrate_with_redo(&fixture)?;
    let redo = history.plan_redo(&live, fixture.binding)?;
    let (mut candidate, _, target, _) = redo.into_parts();
    let before = candidate.undo_len(&target, fixture.binding)?;
    let ui = observe_target(&mut fixture, &target)?;
    candidate.observe_before(LATER, &target, fixture.binding, ui)?;
    assert_eq!(candidate.undo_len(&target, fixture.binding)?, before);
    let undo = candidate.plan_undo(&target, fixture.binding)?;
    assert_eq!(undo.result().text(), fixture.initial.text());
    assert_eq!(undo.ui_restore(), Some(&fixture.initial_ui));
    Ok(())
}

fn observe_target(
    fixture: &mut Fixture,
    target: &DocumentSnapshot,
) -> TestResult<KucUiSelectionSnapshot> {
    let mut events = crate::functional_run::FunctionalRunState::key(
        egui::Key::ArrowRight,
        egui::Modifiers::NONE,
    );
    events.push(egui::Event::Text("x".into()));
    let mut passes = capture::observe(
        &fixture.context,
        &mut fixture.editor,
        &fixture.host,
        capture::input(LATER, events),
        false,
    )?;
    assert_eq!(passes.len(), 1);
    let pass = passes.pop().ok_or("real redo-target observation missing")?;
    assert_eq!(pass.after_document.text(), target.text());
    assert_eq!(pass.after_document.selection(), target.selection());
    pass.after
        .snapshot()
        .cloned()
        .ok_or_else(|| "real target UI missing".into())
}
