use crate::functional_run::{FunctionalRunError, FunctionalRunState};
use crate::host_types::StorybookRootFrame;
#[cfg(test)]
use crate::host_types::{STORYBOOK_VIEWPORT_HEIGHT, STORYBOOK_VIEWPORT_WIDTH};
use crate::root_runtime::{StorybookProjection, StorybookRootError};
#[cfg(test)]
use katana_ui_core::egui::text_command_surface::FullTextCommandSurfaceRawInputStage;
#[cfg(test)]
use katana_ui_core::egui::text_command_surface::FullTextCommandSurfaceScenarioId;
use std::path::Path;
mod constructors;
#[path = "host_workspace/mod.rs"]
pub(crate) mod host_workspace;
use crate::root_runtime::AppDomainError;
pub(crate) use host_workspace::WorkspaceLifecycle;
use host_workspace::diagnostics::{DiagnosticRecord, WorkspaceDiagnosticConsumer};
pub(crate) use host_workspace::{WorkspaceStartupError, WorkspaceUpdateError};

type KucInteractionLocatorCallback<'a> =
    &'a mut dyn FnMut(&katana_ui_core::egui::text_command_surface::KucInteractionLocator);

pub(crate) struct StorybookHost {
    pub(crate) projection: Box<dyn StorybookProjection>,
    pub(crate) workspace: Option<WorkspaceLifecycle>,
    pub(crate) diagnostics: WorkspaceDiagnosticConsumer,
    functional_run: Option<FunctionalRunState>,
    #[cfg(test)]
    stages: Vec<FullTextCommandSurfaceRawInputStage>,
}

impl StorybookHost {
    pub(crate) fn claim_functional_frame(
        &mut self,
        frame: u64,
    ) -> Result<bool, FunctionalRunError> {
        self.diagnostics
            .ensure_active()
            .map_err(FunctionalRunError::Host)?;
        self.functional_run
            .as_mut()
            .ok_or(FunctionalRunError::DiagnosticProvider)?
            .claim(frame)
            .map_err(|error| {
                FunctionalRunError::Frame(crate::root_runtime::RawDebugError::new(error))
            })
    }

    pub(crate) fn functional_context(&self) -> Result<egui::Context, FunctionalRunError> {
        self.functional_run
            .as_ref()
            .map(FunctionalRunState::context)
            .ok_or(FunctionalRunError::DiagnosticProvider)
    }

    pub(crate) fn begin_workspace_update(
        &mut self,
        context: &egui::Context,
    ) -> Result<(), StorybookRootError> {
        self.diagnostics.ensure_active()?;
        let (report, result) = self.workspace.as_mut().map_or((None, Ok(())), |workspace| {
            workspace.poll_claimed_frame(context)
        });
        self.diagnostics.complete(
            report.into_iter().map(DiagnosticRecord::Poll).collect(),
            result.map_err(AppDomainError::WorkspaceUpdate),
        )
    }

    #[cfg(test)]
    pub(crate) fn scenario_stages(&self) -> &[FullTextCommandSurfaceRawInputStage] {
        &self.stages
    }

    pub(crate) fn show(
        &mut self,
        ui: &mut egui::Ui,
        output_dir: &Path,
        stage_id: &str,
        callback: &mut dyn FnMut(
            &katana_ui_core::egui::text_command_surface::KucInteractionLocator,
        ),
    ) -> Result<StorybookRootFrame, StorybookRootError> {
        self.diagnostics.ensure_active()?;
        let result = self
            .projection
            .show_write_artifact_and_forward_once(ui, output_dir, stage_id, callback);
        let records = self.effect_records(ui.ctx().cumulative_frame_nr());
        self.diagnostics.complete(records, result)
    }

    #[cfg(test)]
    pub(crate) fn show_interactive(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Result<katana_language_editor_egui::KucRootBindingReceipt, StorybookRootError> {
        self.show_interactive_with_locator(ui, None)
    }

    pub(crate) fn show_interactive_with_locator(
        &mut self,
        ui: &mut egui::Ui,
        callback: Option<KucInteractionLocatorCallback<'_>>,
    ) -> Result<katana_language_editor_egui::KucRootBindingReceipt, StorybookRootError> {
        self.diagnostics.ensure_active()?;
        let result = match callback {
            Some(callback) => self.projection.show_interactive_with_locator(ui, callback),
            None => self.projection.show_interactive(ui),
        };
        let records = self.effect_records(ui.ctx().cumulative_frame_nr());
        self.diagnostics.complete(records, result)
    }

    pub(crate) fn effect_records(&self, frame: u64) -> Vec<DiagnosticRecord> {
        self.workspace
            .as_ref()
            .map_or_else(Vec::new, |workspace| workspace.effect_records(frame))
    }

    #[cfg(all(test, target_os = "macos", feature = "native-acceptance"))]
    pub(crate) fn show_interactive_with_closed_frame(
        &mut self,
        ui: &mut egui::Ui,
        callback: &mut dyn FnMut(
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
        ),
    ) -> Result<katana_language_editor_egui::KucRootBindingReceipt, StorybookRootError> {
        self.diagnostics.ensure_active()?;
        let result = self
            .projection
            .show_interactive_with_closed_frame(ui, callback);
        let records = self.effect_records(ui.ctx().cumulative_frame_nr());
        self.diagnostics.complete(records, result)
    }

    #[cfg(test)]
    pub(crate) fn render_scenario_frames(
        &mut self,
        output_dir: &Path,
        scenario_id: FullTextCommandSurfaceScenarioId,
    ) -> Result<Vec<StorybookRootFrame>, Box<dyn std::error::Error>> {
        let context = egui::Context::default();
        let stages = self.stages.clone();
        stages
            .iter()
            .enumerate()
            .map(|(index, stage)| {
                self.render_scenario_frame(&context, output_dir, scenario_id, index, stage)
            })
            .collect()
    }

    #[cfg(test)]
    fn render_scenario_frame(
        &mut self,
        context: &egui::Context,
        output_dir: &Path,
        scenario_id: FullTextCommandSurfaceScenarioId,
        index: usize,
        stage: &FullTextCommandSurfaceRawInputStage,
    ) -> Result<StorybookRootFrame, Box<dyn std::error::Error>> {
        let mut input = scenario_input();
        stage.apply_to(&mut input);
        let mut result = None;
        let mut no_op =
            |_locator: &katana_ui_core::egui::text_command_surface::KucInteractionLocator| {};
        let mut output = context.run_ui(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                result = Some(self.show(
                    ui,
                    output_dir,
                    &format!("{scenario_id:?}-{index:04}"),
                    &mut no_op,
                ));
            });
        });
        /* WHY: Headless evidence is emitted by the KUC root; no egui texture backend exists here. */
        output.textures_delta.clear();
        Ok(result.ok_or_else(|| "scenario root did not render".to_string())??)
    }
}

#[cfg(test)]
fn scenario_input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(
                STORYBOOK_VIEWPORT_WIDTH as f32,
                STORYBOOK_VIEWPORT_HEIGHT as f32,
            ),
        )),
        ..egui::RawInput::default()
    }
}
