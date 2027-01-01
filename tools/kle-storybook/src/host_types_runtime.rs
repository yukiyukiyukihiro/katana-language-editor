use crate::functional_run::{FunctionalRunError, FunctionalRunState};
#[cfg(test)]
use crate::host_types::StorybookRootFrame;
#[cfg(test)]
use crate::host_types::{STORYBOOK_VIEWPORT_HEIGHT, STORYBOOK_VIEWPORT_WIDTH};
use crate::root_runtime::{StorybookProjection, StorybookRootError};
mod captured;
#[cfg(test)]
pub(crate) use captured::CaptureResult;
pub(crate) use captured::CapturedPasses;
#[cfg(test)]
use katana_ui_core::egui::text_command_surface::FullTextCommandSurfaceRawInputStage;
#[cfg(test)]
use katana_ui_core::egui::text_command_surface::FullTextCommandSurfaceScenarioId;
#[cfg(test)]
use std::path::Path;
mod constructors;
#[path = "host_workspace/mod.rs"]
pub(crate) mod host_workspace;
use crate::root_runtime::AppDomainError;
pub(crate) use host_workspace::WorkspaceLifecycle;
use host_workspace::diagnostics::{DiagnosticRecord, WorkspaceDiagnosticConsumer};
pub(crate) use host_workspace::{WorkspaceStartupError, WorkspaceUpdateError};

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

    pub(crate) fn effect_records(&self, frame: u64) -> Vec<DiagnosticRecord> {
        self.workspace
            .as_ref()
            .map_or_else(Vec::new, |workspace| workspace.effect_records(frame))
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
        let stage_id = format!("{scenario_id:?}-{index:04}");
        let (root, artifact) =
            self.run_captured(context, input, true, Some((output_dir, &stage_id)))?;
        Ok(root.with_artifact(artifact.ok_or(AppDomainError::WrongStage)?))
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
