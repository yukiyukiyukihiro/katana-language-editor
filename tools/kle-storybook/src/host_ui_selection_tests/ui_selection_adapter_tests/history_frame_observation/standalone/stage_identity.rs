use super::super::{TestResult, input, support};
use katana_language_editor_egui::{
    BoundInputSession, EguiTextCommandSurfaceEditor, StageError, StageForwardError,
    StageUnforwardedInput,
};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceRootEventTransport, KucRootEventBatchForwarder,
};
use kle_storybook_host::{FunctionalEditorHost, HostError, LeaseProvider, StandaloneForwardError};
use std::convert::Infallible;
#[path = "stage_identity/dispatch.rs"]
mod dispatch;

pub(super) type Session = BoundInputSession<LeaseProvider>;
type Fixture = (FunctionalEditorHost, Box<Session>, egui::Context);

fn fixture() -> TestResult<Fixture> {
    let (host, editor, context) = super::super::fixture()?;
    Ok((
        host,
        Box::new(BoundInputSession::retained(*editor)),
        context,
    ))
}

fn session_for(host: &FunctionalEditorHost) -> TestResult<Box<Session>> {
    let editor =
        EguiTextCommandSurfaceEditor::new(LeaseProvider::new(host.clone())).map_err(debug_error)?;
    Ok(Box::new(BoundInputSession::retained(editor)))
}

pub(super) fn debug_error(error: impl std::fmt::Debug) -> std::io::Error {
    std::io::Error::other(format!("{error:?}"))
}

const TIME: f64 = 100.0;

#[path = "stage_identity/origin.rs"]
mod origin;

fn draw(
    session: &mut Session,
    context: &egui::Context,
    events: Vec<egui::Event>,
) -> TestResult<StageUnforwardedInput<LeaseProvider>> {
    draw_at(session, context, TIME, events)
}

pub(super) fn draw_at(
    session: &mut Session,
    context: &egui::Context,
    time: f64,
    events: Vec<egui::Event>,
) -> TestResult<StageUnforwardedInput<LeaseProvider>> {
    let mut raw = input(time, events);
    support::set_viewport(&mut raw);
    let mut results = Vec::new();
    let output = context.run_ui(raw, |ui| results.push(session.show_current_unforwarded(ui)));
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    Ok(crate::test_support_frame_results::finish(results, completed).map_err(debug_error)?)
}

#[derive(Default)]
struct Skip(usize);

impl KucRootEventBatchForwarder for Skip {
    type Error = Infallible;
    fn forward_root_event_batch(
        &mut self,
        _: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Infallible> {
        self.0 += 1;
        Ok(())
    }
}

#[test]
fn standalone_foreign_key_does_not_open_a_stage_or_change_a_root() -> TestResult {
    let (a, mut root_a, _) = fixture()?;
    let (b, mut root_b, _) = fixture()?;
    let (state_a, state_b) = (a.state(), b.state());
    let before_a = root_a.ui_selection_before_input();
    let before_b = root_b.ui_selection_before_input();
    let key_b = root_b.begin_session().map_err(debug_error)?;
    assert!(matches!(
        a.begin_standalone_input(key_b),
        Err(HostError::WrongProvider)
    ));
    let (scope, projection) =
        a.begin_standalone_input(root_a.begin_session().map_err(debug_error)?)?;
    assert!(matches!(
        root_b.synchronize_stage(projection),
        Err(StageError::Mismatch)
    ));
    assert_eq!(
        before_a.snapshot(),
        root_a.ui_selection_before_input().snapshot()
    );
    assert_eq!(
        before_b.snapshot(),
        root_b.ui_selection_before_input().snapshot()
    );
    assert_eq!(a.state(), state_a);
    assert_eq!(b.state(), state_b);
    drop(scope);
    Ok(())
}

#[test]
fn standalone_foreign_genuine_root_and_carrier_are_rejected_before_kuc() -> TestResult {
    for events in [Vec::new(), vec![egui::Event::Text("b".into())]] {
        let (a, mut root_a, _) = fixture()?;
        let (b, mut root_b, context) = fixture()?;
        let (state_a, state_b) = (a.state(), b.state());
        let (scope_a, projection_a) =
            a.begin_standalone_input(root_a.begin_session().map_err(debug_error)?)?;
        root_a
            .synchronize_stage(projection_a)
            .map_err(debug_error)?;
        let (scope_b, projection_b) =
            b.begin_standalone_input(root_b.begin_session().map_err(debug_error)?)?;
        root_b
            .synchronize_stage(projection_b)
            .map_err(debug_error)?;
        let frame_b = draw(&mut root_b, &context, events)?;
        let mut dispatch = Skip::default();
        let bound = root_b.bind(frame_b, &mut dispatch).map_err(debug_error)?;
        assert!(matches!(
            scope_a.forward(bound),
            Err(StandaloneForwardError::Stage(StageForwardError::Mismatch))
        ));
        assert_eq!(dispatch.0, 0);
        drop(scope_b);
        assert_eq!(a.state(), state_a);
        assert_eq!(b.state(), state_b);
    }
    Ok(())
}

#[test]
fn standalone_same_provider_new_stage_cannot_reuse_a_foreign_pass() -> TestResult {
    let (host, mut root_a, context) = fixture()?;
    let mut root_b = session_for(&host)?;
    let (scope_a, projection_a) =
        host.begin_standalone_input(root_a.begin_session().map_err(debug_error)?)?;
    root_a
        .synchronize_stage(projection_a)
        .map_err(debug_error)?;
    let key_b = root_b.begin_session().map_err(debug_error)?;
    assert!(matches!(
        host.begin_standalone_input(key_b),
        Err(HostError::PendingHistoryInput)
    ));
    let frame = draw(&mut root_a, &context, Vec::new())?;
    drop(scope_a);
    root_b.cancel();
    let (scope_b, projection_b) =
        host.begin_standalone_input(root_b.begin_session().map_err(debug_error)?)?;
    root_b
        .synchronize_stage(projection_b)
        .map_err(debug_error)?;
    assert!(matches!(
        root_b.bind(frame, &mut Skip::default()),
        Err(StageError::Mismatch)
    ));
    drop(scope_b);
    Ok(())
}
