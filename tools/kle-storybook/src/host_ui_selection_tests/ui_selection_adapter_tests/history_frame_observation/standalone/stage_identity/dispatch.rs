use super::super::super::SEED;
use super::{
    EguiTextCommandSurfaceRootEventTransport, KucRootEventBatchForwarder, StageForwardError,
    StandaloneForwardError, TestResult, debug_error, draw, fixture,
};
use super::{FunctionalEditorHost, HostError, Session, Skip};
use crate::root_runtime::StorybookGenericRootForwarder;

struct FailAfterDispatch;

impl KucRootEventBatchForwarder for FailAfterDispatch {
    type Error = &'static str;

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        StorybookGenericRootForwarder::default()
            .forward_root_event_batch(transport)
            .map_err(|_| "KUC dispatch refused")?;
        Err("after opaque delivery")
    }
}

#[test]
fn standalone_forward_error_after_actual_opaque_delivery_does_not_commit() -> TestResult {
    let (host, mut root, context) = fixture()?;
    let before = host.state();
    let (scope, projection) =
        host.begin_standalone_input(root.begin_session().map_err(debug_error)?)?;
    root.synchronize_stage(projection).map_err(debug_error)?;
    let pending = draw(&mut root, &context, vec![egui::Event::Text("a".into())])?;
    let mut dispatch = FailAfterDispatch;
    let input = root.bind(pending, &mut dispatch).map_err(debug_error)?;
    use katana_language_editor_egui::KucRootBindingError;
    use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventBatchForwardError;
    assert!(matches!(
        scope.forward(input),
        Err(StandaloneForwardError::Stage(StageForwardError::Root(
            KucRootBindingError::Forward(
                EguiTextCommandSurfaceRootEventBatchForwardError::Forwarder(
                    "after opaque delivery"
                )
            )
        )))
    ));
    assert_eq!(host.state(), before);
    let _next = host.begin_standalone_input(root.begin_session().map_err(debug_error)?)?;
    Ok(())
}
#[test]
fn standalone_skipped_handler_is_not_idle_and_does_not_keep_stage_open() -> TestResult {
    let (host, mut root, context) = fixture()?;
    let (scope, projection) =
        host.begin_standalone_input(root.begin_session().map_err(debug_error)?)?;
    root.synchronize_stage(projection).map_err(debug_error)?;
    let before = host.state();
    let frame = draw(&mut root, &context, Vec::new())?;
    let mut dispatch = Skip::default();
    let bound = root.bind(frame, &mut dispatch).map_err(debug_error)?;
    assert!(matches!(
        scope.forward(bound),
        Err(StandaloneForwardError::Host(
            HostError::InvalidHistoryObservation
        ))
    ));
    assert_eq!(dispatch.0, 1);
    assert_eq!(host.state(), before);
    genuine_idle(&host, &mut root, &context)?;
    assert_eq!(host.state().text, SEED);
    Ok(())
}

fn genuine_idle(
    host: &FunctionalEditorHost,
    root: &mut Session,
    context: &egui::Context,
) -> TestResult {
    let (scope, projection) =
        host.begin_standalone_input(root.begin_session().map_err(debug_error)?)?;
    root.synchronize_stage(projection).map_err(debug_error)?;
    let frame = draw(root, context, Vec::new())?;
    let mut dispatch = StorybookGenericRootForwarder::default();
    let bound = scope
        .forward(root.bind(frame, &mut dispatch).map_err(debug_error)?)
        .map_err(debug_error)?;
    assert!(bound.receipt().consumed_once());
    dispatch.into_evidence().map_err(debug_error)?;
    let (raw, _) = bound.complete()?;
    assert_eq!(raw.text(), SEED);
    Ok(())
}

#[test]
fn deferred_text_undo_text_keeps_raw_input_and_rejects_commit() -> TestResult {
    use super::super::super::{ByteSelection, FIRST_TIME, NEXT_TIME, ordering::same_frame_events};
    let (host, mut session, context) = fixture()?;
    for (time, events, text) in [
        (FIRST_TIME, vec![egui::Event::Text("a".into())], "a"),
        (NEXT_TIME, same_frame_events(true), "abc"),
    ] {
        let key = session.begin_session().map_err(debug_error)?;
        let (scope, projection) = host.begin_standalone_input(key)?;
        session.synchronize_stage(projection).map_err(debug_error)?;
        let frame = super::draw_at(&mut session, &context, time, events)?;
        let mut dispatch = StorybookGenericRootForwarder::default();
        let input = session.bind(frame, &mut dispatch).map_err(debug_error)?;
        let bound = scope.forward(input).map_err(debug_error)?;
        assert!(bound.receipt().consumed_once());
        dispatch.into_evidence().map_err(debug_error)?;
        let (raw, _) = bound.complete()?;
        assert_eq!(raw.text(), text);
        assert_eq!(raw.selection(), ByteSelection::new(text.len(), text.len()));
        assert_eq!(host.state().text, "a");
        assert_eq!(host.state().selection, ByteSelection::new(1, 1));
    }
    assert_eq!(
        host.last_effect_error(),
        Some(HostError::MixedEditAndHistory.to_string())
    );
    Ok(())
}
