use super::{AppDomainError, StorybookHost, StorybookRootError};
use crate::root_runtime::{FinishedRoot, RootPass};
use katana_ui_core::egui::OpaqueRootArtifactReceipt;
use std::path::Path;

#[derive(Default)]
pub(crate) struct CapturedPasses {
    pub(crate) results: Vec<Result<RootPass, AppDomainError>>,
    pub(crate) pass: (u64, usize, u64),
}

impl CapturedPasses {
    pub(crate) fn run(&mut self, host: &mut StorybookHost, ui: &mut egui::Ui, panel: bool) {
        self.pass = (
            ui.ctx().cumulative_frame_nr(),
            ui.ctx().current_pass_index(),
            ui.ctx().cumulative_pass_nr(),
        );
        let result = if panel {
            egui::CentralPanel::default()
                .show(ui, |ui| host.projection.show_current_unforwarded(ui))
                .inner
        } else {
            host.projection.show_current_unforwarded(ui)
        };
        self.results.push(result);
    }
}

pub(crate) type CaptureResult = (FinishedRoot, Option<OpaqueRootArtifactReceipt>);

impl StorybookHost {
    pub(crate) fn prepare_capture(&mut self, frame: u64) -> Result<(), StorybookRootError> {
        self.diagnostics.ensure_active()?;
        let result = self.projection.prepare_unforwarded();
        if result.is_ok() {
            return Ok(());
        }
        self.projection.cancel_unforwarded();
        let records = self.effect_records(frame);
        self.diagnostics.complete(records, result)
    }

    pub(crate) fn run_captured(
        &mut self,
        context: &egui::Context,
        input: egui::RawInput,
        panel: bool,
        artifact: Option<(&Path, &str)>,
    ) -> Result<CaptureResult, StorybookRootError> {
        self.prepare_capture(context.cumulative_frame_nr())?;
        let mut capture = CapturedPasses::default();
        let output = context.run_ui(input, |ui| capture.run(self, ui, panel));
        let completed = output.platform_output.num_completed_passes;
        output.drop_without_applying_deltas();
        self.finish_captured(capture, completed, artifact)
    }

    pub(crate) fn finish_captured(
        &mut self,
        capture: CapturedPasses,
        completed: usize,
        artifact: Option<(&Path, &str)>,
    ) -> Result<CaptureResult, StorybookRootError> {
        if let Err(error) = self.diagnostics.ensure_active() {
            self.projection.cancel_unforwarded();
            return Err(error);
        }
        let result = crate::test_support_frame_results::finish(capture.results, completed)
            .map_err(|error| AppDomainError::RootPasses(Box::new(error)))
            .and_then(|pass| self.finish_root(pass, artifact));
        self.projection.cancel_unforwarded();
        let records = self.effect_records(capture.pass.0);
        self.diagnostics.complete(records, result)
    }

    fn finish_root(
        &mut self,
        pass: RootPass,
        artifact: Option<(&Path, &str)>,
    ) -> Result<CaptureResult, AppDomainError> {
        let standalone = matches!(&pass, RootPass::Standalone(_));
        let receipt = artifact
            .map(|(dir, stage)| pass.write_artifact(dir, stage))
            .transpose()?;
        let root = self.projection.forward_unforwarded(pass)?;
        debug_assert_eq!(root.input.is_some(), standalone);
        debug_assert_eq!(
            root.before.phase(),
            katana_ui_core::egui::text_command_surface::KucUiSelectionPhase::BeforeInput
        );
        Ok((root, receipt))
    }
}
