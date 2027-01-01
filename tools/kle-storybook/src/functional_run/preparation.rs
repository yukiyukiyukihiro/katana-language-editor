use super::FunctionalRunError;
use crate::host_types::StorybookHost;
use crate::root_runtime::AppDomainError;

impl StorybookHost {
    pub(crate) fn prepare_input_frame(
        &mut self,
        context: &egui::Context,
    ) -> Result<(), FunctionalRunError> {
        if !self.claim_functional_frame(context.cumulative_frame_nr())? {
            return Err(FunctionalRunError::AlreadyPreparedFrame);
        }
        self.begin_workspace_update(context)
            .map_err(FunctionalRunError::Host)?;
        self.advance_workspace_ui_pass(context)?;
        self.prepare_capture(context.cumulative_frame_nr())
            .map_err(FunctionalRunError::Host)
    }

    pub(super) fn advance_workspace_ui_pass(
        &mut self,
        context: &egui::Context,
    ) -> Result<(), FunctionalRunError> {
        let (records, result) = self
            .workspace
            .as_ref()
            .map_or((Vec::new(), Ok(())), |workspace| {
                workspace.advance_ui_pass(context)
            });
        self.diagnostics
            .complete(records, result.map_err(AppDomainError::WorkspaceUpdate))
            .map_err(FunctionalRunError::Host)
    }
}
