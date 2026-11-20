use super::*;
use kle_storybook_host::{WorkspaceEffectOutcome, WorkspaceProjectionError};

#[test]
fn genuine_terminal_restore_failure_rolls_back_its_own_frame_before() -> TestResult {
    let mut fixture = Fixture::new()?;
    let other = seed_foreign_target(&mut fixture)?;
    let mut fixture = fixture.bind();
    fixture.frame(FIRST_TIME, vec![egui::Event::Text("a".into())], "a")?;
    let before = fixture.host.state();
    let ui = fixture.session.ui_selection_before_input();
    let foreign = other.ui_selection_before_input();
    let pending = fixture.draw(NEXT_TIME, same_frame_events(false), "ab")?;
    let mut forwarder = StorybookGenericRootForwarder::default();
    let bound = fixture
        .session
        .bind(pending.frame, &mut forwarder)
        .map_err(debug_error)?;
    let result = pending.staging.forward_complete_runtime(bound);
    assert!(result.is_err());
    assert_eq!(fixture.host.state(), before);
    assert_eq!(
        fixture.session.ui_selection_before_input().snapshot(),
        ui.snapshot()
    );
    assert_eq!(
        other.ui_selection_before_input().snapshot(),
        foreign.snapshot()
    );
    assert_restore_failure(&fixture);
    fixture.disk()
}

const FOREIGN_SEED_LEAD: f64 = 1.0;

fn seed_foreign_target(fixture: &mut Fixture) -> TestResult<Box<Editor>> {
    let mut other =
        Box::new(Editor::new(fixture.editor.projection_provider().clone()).map_err(debug_error)?);
    support::capture(&fixture.context, &mut other)?;
    let foreign_selection_time = fixture
        .context
        .input(|input| input.time + f64::from(input.predicted_dt));
    assert!(foreign_selection_time < FIRST_TIME);
    let frame = render_frame(
        &fixture.context,
        &mut other,
        input(foreign_selection_time, FunctionalRunState::select_all()),
    )
    .map_err(std::io::Error::other)?;
    let binding = fixture
        .editor
        .projection_provider()
        .active_history_binding()?
        .ok_or("no binding")?;
    /* WHY: 公開履歴口に渡された別rootの保存点も、KUCの本物のrestoreで拒否させる。 */
    fixture.host.observe_history_before(
        FIRST_TIME - FOREIGN_SEED_LEAD,
        binding,
        committed_selection(&frame)?,
    )?;
    fixture.log.drain();
    Ok(other)
}

fn assert_restore_failure(fixture: &BoundFixture) {
    let outcomes = fixture.log.drain();
    assert!(
        matches!(outcomes.as_slice(),
        [WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::HistoryRestore(message))]
        if message.contains("DifferentRoot") && !message.contains("rollback failed")),
        "expected one original restore fault after successful rollback: {outcomes:?}"
    );
}
