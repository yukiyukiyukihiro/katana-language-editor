#![cfg(test)]

use super::{
    RawDebugError, StorybookDispatchEvidenceError, StorybookForwardError,
    StorybookGenericRootForwarder,
};
use crate::host_types::StorybookProjectionProvider;
use katana_language_editor_egui::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame,
    EguiTextCommandSurfaceRootEventTransport, EguiTextCommandSurfaceRootFactory,
    FullTextCommandSurfaceScenarioId, KucOpaqueHostEffectBatch, KucOpaqueHostEffectError,
    KucRootEventBatchForwarder,
};
use std::{cell::Cell, path::PathBuf, rc::Rc};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
const WIDTH: f32 = 960.0;
const HEIGHT: f32 = 720.0;

#[test]
fn failed_new_transport_cannot_return_the_previous_success_receipt() -> TestResult {
    let mut root = root()?;
    let context = egui::Context::default();
    let mut forwarder = StorybookGenericRootForwarder::default();
    frame(&context, &mut root)?
        .forward_events_once(&mut forwarder)
        .map_err(RawDebugError::new)?;
    assert!(forwarder.dispatch_receipt.is_some());
    assert_current_trace(&forwarder);
    let directory = tempfile::tempdir()?;
    assert!(std::fs::read(directory.path()).is_err());
    let second = frame(&context, &mut root)?;
    let attempted = Rc::new(Cell::new(false));
    let mut failing = ReadDirectoryFailure {
        inner: &mut forwarder,
        path: directory.path().to_owned(),
        attempted: Rc::clone(&attempted),
    };
    assert!(second.forward_events_once(&mut failing).is_err());
    assert!(attempted.get());
    assert!(matches!(
        forwarder.into_evidence(),
        Err(StorybookDispatchEvidenceError::MissingDispatchReceipt)
    ));
    Ok(())
}

fn root() -> TestResult<EguiTextCommandSurfaceHostRoot> {
    let (mut provider, _) =
        StorybookProjectionProvider::for_scenario(FullTextCommandSurfaceScenarioId::Resting)?;
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(provider.retain_lease().map_err(RawDebugError::new)?)
        .map_err(|error| RawDebugError::new(error).into())
}

fn assert_current_trace(forwarder: &StorybookGenericRootForwarder) {
    assert!(
        forwarder
            .callbacks
            .reconcile(&forwarder.class_dispatch_records)
            .is_ok()
    );
}

fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
) -> TestResult<EguiTextCommandSurfaceHostRootFrame> {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(WIDTH, HEIGHT),
        )),
        ..Default::default()
    };
    let mut frames = Vec::new();
    let mut output = context.run_ui(input, |ui| {
        egui::CentralPanel::default().show(ui, |ui| frames.push(root.show(ui)));
    });
    output.textures_delta.clear();
    assert_eq!(output.platform_output.num_completed_passes, 1);
    assert_eq!(frames.len(), 1);
    frames
        .pop()
        .ok_or("missing root frame")?
        .map_err(|error| RawDebugError::new(error).into())
}

struct ReadDirectoryFailure<'a> {
    inner: &'a mut StorybookGenericRootForwarder,
    path: PathBuf,
    attempted: Rc<Cell<bool>>,
}

impl KucRootEventBatchForwarder for ReadDirectoryFailure<'_> {
    type Error = StorybookForwardError;

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        let path = self.path.clone();
        let attempted = Rc::clone(&self.attempted);
        let effect = KucOpaqueHostEffectBatch::from_handler(move || {
            attempted.set(true);
            std::fs::read(path)
                .map(|_| ())
                .map_err(|_| KucOpaqueHostEffectError)
        });
        self.inner
            .forward_root_event_batch(transport.with_opaque_host_effect_batch(effect))
    }
}
