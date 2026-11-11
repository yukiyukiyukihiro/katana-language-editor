use super::{WorkspaceLifecycle, WorkspaceStartupError, diagnostics::DiagnosticRecord};
use kle_storybook_host::WorkspaceProjectionError;

impl WorkspaceLifecycle {
    pub(crate) fn configure_search_dialog(&mut self) -> Result<(), WorkspaceStartupError> {
        if self.dialogs.is_some() {
            return Ok(());
        }
        let provider = self
            .provider
            .clone()
            .initialize_workspace_search()
            .map_err(WorkspaceStartupError::Projection)?;
        let dialogs = provider
            .search_dialog_log()
            .ok_or(WorkspaceStartupError::Projection(
                WorkspaceProjectionError::MissingDialogPort,
            ))?;
        self.provider = provider;
        self.dialogs = Some(dialogs);
        Ok(())
    }

    pub(super) fn dialog_records(&self, frame: u64) -> Vec<DiagnosticRecord> {
        self.dialogs
            .as_ref()
            .into_iter()
            .flat_map(|log| log.drain())
            .map(|outcome| DiagnosticRecord::DialogEffect { frame, outcome })
            .collect()
    }
}
