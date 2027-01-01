mod identity;
#[cfg(test)]
mod identity_tests;
mod input;
mod model;
mod projection;

pub use input::FilenameDialogInputError;
pub use model::FilenameDialogSession;
pub use projection::{
    FilenameDialogLabels, FilenameDialogProjection, FilenameDialogProjectionError,
    FilenameDialogSelection,
};

impl FilenameDialogSession {
    pub fn clear_workspace_results(&mut self) {
        self.search.clear_workspace_results();
    }
}
