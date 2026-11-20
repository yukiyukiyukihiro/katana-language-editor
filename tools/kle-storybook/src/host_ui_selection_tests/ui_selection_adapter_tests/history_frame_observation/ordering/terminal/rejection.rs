use super::*;
use kle_storybook_host::{
    CompleteRuntimeError, HostError, ObservedIsolatedHistoryError, StagedForwardError,
    WorkspaceDialogLabels, WorkspaceEffectOutcome, WorkspaceProjectionError, WorkspaceRejection,
};

#[test]
fn direct_terminal_undo_rejects_before_owner_transition_and_preserves_direct_history() -> TestResult
{
    let mut fixture = Fixture::new()?;
    render_frame(
        &fixture.context,
        &mut fixture.editor,
        input(FIRST_TIME, vec![egui::Event::Text("a".into())]),
    )
    .map_err(std::io::Error::other)?;
    fixture.log.drain();
    let before = fixture.host.state();
    let notice = fixture.host.last_effect_error();
    let mut fixture = fixture.bind();
    let pending = fixture.draw(NEXT_TIME, same_frame_events(false), "ab")?;
    let mut forwarder = StorybookGenericRootForwarder::default();
    let bound = fixture
        .session
        .bind(pending.frame, &mut forwarder)
        .map_err(debug_error)?;
    let result = pending.staging.forward_complete_runtime(bound);
    assert!(result.is_err());
    assert_eq!(fixture.host.state(), before);
    assert_eq!(fixture.host.last_effect_error(), notice);
    assert_direct_rejected(&fixture);
    assert_direct_undo_redo(&mut fixture)?;
    fixture.disk()
}

const DIRECT_UNDO_DELAY: f64 = 0.1;
const DIRECT_REDO_DELAY: f64 = 0.2;

fn assert_direct_rejected(fixture: &BoundFixture) {
    assert!(matches!(
        fixture.log.drain().as_slice(),
        [WorkspaceEffectOutcome::OperationRejected(
            HostError::UnobservedTerminalHistory
        )]
    ));
}

fn assert_direct_undo_redo(fixture: &mut BoundFixture) -> TestResult {
    for (time, modifiers, text, selection) in [
        (
            NEXT_TIME + DIRECT_UNDO_DELAY,
            egui::Modifiers::COMMAND,
            SEED,
            ByteSelection::new(0, SEED.len()),
        ),
        (
            NEXT_TIME + DIRECT_REDO_DELAY,
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            "a",
            ByteSelection::new(1, 1),
        ),
    ] {
        let events = FunctionalRunState::key(egui::Key::Z, modifiers);
        let presented = fixture.host.state().text;
        let pending = fixture.draw(time, events, &presented)?;
        fixture.complete(pending)?;
        assert_eq!(fixture.host.state().text, text);
        assert_eq!(fixture.host.state().selection, selection);
    }
    Ok(())
}

#[test]
fn already_forwarded_terminal_refuses_another_editor_without_sync_or_rollback() -> TestResult {
    let mut fixture = Fixture::new()?;
    fixture.seed_observed()?;
    let mut other =
        Box::new(Editor::new(fixture.editor.projection_provider().clone()).map_err(debug_error)?);
    let observed = fixture.forward_unbound()?;
    let source = fixture.host.state();
    let original = fixture.editor.ui_selection_before_input();
    let foreign = other.ui_selection_before_input();
    assert!(matches!(
        observed.complete_runtime(&mut other),
        Err(CompleteRuntimeError::Restore(
            ObservedIsolatedHistoryError::Rejected(WorkspaceRejection::UnboundHistoryRoot)
        ))
    ));
    assert_eq!(fixture.host.state(), source);
    assert_observation(&fixture.editor.ui_selection_before_input(), &original);
    assert_observation(&other.ui_selection_before_input(), &foreign);
    assert!(matches!(
        fixture.log.drain().as_slice(),
        [WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::UnboundHistoryRoot
        )]
    ));
    fixture.disk()
}

#[test]
fn already_forwarded_terminal_does_not_assume_even_the_supplied_editor_is_its_owner() -> TestResult
{
    let mut fixture = Fixture::new()?;
    fixture.seed_observed()?;
    let observed = fixture.forward_unbound()?;
    let source = fixture.host.state();
    let ui = fixture.editor.ui_selection_before_input();
    assert!(matches!(
        observed.complete_runtime(&mut fixture.editor),
        Err(CompleteRuntimeError::Restore(
            ObservedIsolatedHistoryError::Rejected(WorkspaceRejection::UnboundHistoryRoot)
        ))
    ));
    assert_eq!(fixture.host.state(), source);
    assert_observation(&fixture.editor.ui_selection_before_input(), &ui);
    assert!(matches!(
        fixture.log.drain().as_slice(),
        [WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::UnboundHistoryRoot
        )]
    ));
    fixture.disk()
}

fn assert_observation(actual: &KucUiSelectionObservation, expected: &KucUiSelectionObservation) {
    assert_eq!(actual.frame_number(), expected.frame_number());
    assert_eq!(actual.phase(), expected.phase());
    assert_eq!(actual.availability(), expected.availability());
    assert_eq!(actual.snapshot(), expected.snapshot());
}

#[test]
fn workspace_foreign_key_and_genuine_foreign_pass_are_rejected_before_dispatch() -> TestResult {
    let mut a = Fixture::new()?.bind();
    let mut b = Fixture::new()?.bind();
    let source = (a.host.state(), b.host.state());
    let key_b = b.session.begin_session().map_err(debug_error)?;
    assert!(matches!(
        a.provider
            .begin_workspace_input(key_b, &WorkspaceDialogLabels::english()),
        Err(WorkspaceProjectionError::WrongProvider)
    ));
    b.session.cancel();
    let frame_a = a.draw(FIRST_TIME, Vec::new(), SEED)?;
    let frame_b = b.draw(FIRST_TIME, vec![egui::Event::Text("a".into())], "a")?;
    let mut forwarder = StorybookGenericRootForwarder::default();
    let bound_b = b
        .session
        .bind(frame_b.frame, &mut forwarder)
        .map_err(debug_error)?;
    assert!(matches!(
        frame_a.staging.forward(bound_b),
        Err(StagedForwardError::WrongProvider)
    ));
    assert!(forwarder.into_evidence().is_err());
    drop(frame_b.staging);
    assert_eq!((a.host.state(), b.host.state()), source);
    assert!(a.log.drain().is_empty());
    assert!(b.log.drain().is_empty());
    Ok(())
}
