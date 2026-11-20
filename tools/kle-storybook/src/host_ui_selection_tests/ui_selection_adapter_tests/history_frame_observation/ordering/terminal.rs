use super::*;
use crate::root_runtime::StorybookGenericRootForwarder;
use katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot;
use kle_storybook_host::DocumentState;

#[path = "terminal/fixture.rs"]
mod fixture;
#[path = "terminal/rejection.rs"]
mod rejection;
#[path = "terminal/rollback.rs"]
mod rollback;
use fixture::{BoundFixture, Fixture};

type Editor = EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>;

pub(super) fn verify() -> TestResult {
    let mut fixture = BoundFixture::observed()?;
    let before = fixture.host.state();
    assert_eq!(before.text, "a");
    assert_eq!(before.selection, ByteSelection::new(1, 1));
    assert_before(&fixture.session);
    let pending = fixture.draw(NEXT_TIME, same_frame_events(false), "ab")?;
    assert_eq!(
        fixture.host.state(),
        before,
        "ab must not be committed before undo"
    );
    let closed = fixture.complete(pending)?;
    let input_end = committed_selection(&closed)?;
    verify_undo_redo(&mut fixture, &input_end)
}

fn verify_undo_redo(fixture: &mut BoundFixture, input_end: &KucUiSelectionSnapshot) -> TestResult {
    assert_restored(&fixture.session, &fixture.selected);
    assert_state(
        &fixture.host.state(),
        SEED,
        ByteSelection::new(0, SEED.len()),
        (0, 1),
    );
    fixture.redo(SEED)?;
    assert_state(
        &fixture.host.state(),
        "ab",
        ByteSelection::new(2, 2),
        (1, 0),
    );
    assert_restored(&fixture.session, input_end);
    fixture.disk()
}

fn assert_before(editor: &katana_language_editor_egui::BoundInputSession<WorkspaceLeaseProvider>) {
    let observation = editor.ui_selection_before_input();
    assert_eq!(observation.phase(), KucUiSelectionPhase::BeforeInput);
    assert_eq!(
        observation.availability(),
        KucUiSelectionAvailability::FocusedEditable
    );
    assert!(observation.snapshot().is_some());
}

#[test]
fn terminal_undo_after_selection_move_uses_genuine_before() -> TestResult {
    let mut fixture = BoundFixture::observed()?;
    let left = FunctionalRunState::key(egui::Key::ArrowLeft, egui::Modifiers::default());
    fixture.frame(NEXT_TIME, left, "a")?;
    assert_eq!(fixture.host.state().selection, ByteSelection::new(0, 0));
    fixture.frame(NEXT_TIME + 0.1, same_frame_events(false), "ba")?;
    assert_state(
        &fixture.host.state(),
        SEED,
        ByteSelection::new(0, SEED.len()),
        (0, 1),
    );
    fixture.redo(SEED)?;
    assert_state(
        &fixture.host.state(),
        "ba",
        ByteSelection::new(1, 1),
        (1, 0),
    );
    fixture.disk()
}

fn committed_selection(
    frame: &katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
) -> TestResult<KucUiSelectionSnapshot> {
    let after = frame.ui_selection_after_input();
    assert_eq!(after.phase(), KucUiSelectionPhase::AfterInput);
    assert_eq!(
        after.availability(),
        KucUiSelectionAvailability::FocusedEditable
    );
    after
        .snapshot()
        .cloned()
        .ok_or_else(|| "missing committed selection".into())
}

fn assert_state(
    state: &DocumentState,
    text: &str,
    selection: ByteSelection,
    counts: (usize, usize),
) {
    assert_eq!(state.text, text);
    assert_eq!(state.selection, selection);
    assert_eq!((state.undo_len, state.redo_len), counts);
}

fn assert_restored(
    editor: &katana_language_editor_egui::BoundInputSession<WorkspaceLeaseProvider>,
    expected: &KucUiSelectionSnapshot,
) {
    assert_eq!(
        editor.ui_selection_before_input().snapshot(),
        Some(expected)
    );
}

fn debug_error(error: impl std::fmt::Debug) -> std::io::Error {
    std::io::Error::other(format!("{error:?}"))
}
