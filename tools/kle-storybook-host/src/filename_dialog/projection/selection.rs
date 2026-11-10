use super::{FilenameDialogProjectionError, FilenameDialogSelection};
use crate::FilenameDialogSession;
use katana_ui_core::egui::text_command_surface::{SelectionDialogEvent, SelectionDialogOperation};
use std::path::PathBuf;

impl FilenameDialogSelection {
    pub fn resolve_selection(
        &self,
        event: &SelectionDialogEvent,
    ) -> Result<Option<PathBuf>, FilenameDialogProjectionError> {
        if event.revision != self.revision {
            return Err(FilenameDialogProjectionError::StaleRevision {
                expected: self.revision,
                received: event.revision,
            });
        }
        let SelectionDialogOperation::ResultSelected { mode, target } = &event.operation else {
            return Err(FilenameDialogProjectionError::UnsupportedOperation);
        };
        if mode != &FilenameDialogSession::mode_target() {
            return Err(FilenameDialogProjectionError::UnknownMode);
        }
        let path = self
            .targets
            .iter()
            .find(|(known, _)| known == target)
            .map(|(_, path)| path)
            .ok_or(FilenameDialogProjectionError::UnknownTarget)?;
        Ok(path.exists().then(|| path.clone()))
    }
}
