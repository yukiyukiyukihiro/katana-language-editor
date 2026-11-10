use super::{WorkspaceAppOwner, WorkspaceOperation, WorkspaceOwnerFault};
use crate::{
    DocumentSelectionReport, FilenameDialogProjectionError, FilenameDialogSelection,
    SelectionIntent,
};
use katana_ui_core::egui::text_command_surface::SelectionDialogEvent;

pub type WorkspaceFilenameSelectionResult =
    Result<Option<WorkspaceOperation<DocumentSelectionReport>>, WorkspaceFilenameSelectionError>;

#[derive(Debug, thiserror::Error)]
pub enum WorkspaceFilenameSelectionError {
    #[error(transparent)]
    Selection(#[from] FilenameDialogProjectionError),
    #[error(transparent)]
    Owner(#[from] WorkspaceOwnerFault),
}

impl WorkspaceAppOwner {
    pub fn select_filename_result(
        &mut self,
        selection: &FilenameDialogSelection,
        event: &SelectionDialogEvent,
    ) -> WorkspaceFilenameSelectionResult {
        let Some(path) = selection.resolve_selection(event)? else {
            return Ok(None);
        };
        self.select_document(&path, SelectionIntent::Foreground)
            .map(Some)
            .map_err(Into::into)
    }
}
