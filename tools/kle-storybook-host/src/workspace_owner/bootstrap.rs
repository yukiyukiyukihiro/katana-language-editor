use super::WorkspaceAppOwner;
use crate::WorkspaceSaveReport;

impl WorkspaceAppOwner {
    pub(crate) fn bootstrap_save(&mut self) -> WorkspaceSaveReport {
        let context = &mut self.context;
        context
            .store
            .save_settings_only(&context.documents, &mut context.settings_save_error)
    }
}
