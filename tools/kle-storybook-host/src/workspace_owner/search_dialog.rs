mod apply;
mod labels;
mod model;
mod plan;
mod projection;
mod projection_key;

pub use model::{WorkspaceDialogError, WorkspaceDialogLabels, WorkspaceDialogOutcome};

use crate::{FilenameDialogSession, WorkspaceMarkdownDialogSession};
use katana_ui_core::egui::text_command_surface::KucDialogTarget;

#[derive(Debug, Default)]
pub struct WorkspaceSearchDialog {
    filename: FilenameDialogSession,
    markdown: WorkspaceMarkdownDialogSession,
    active_mode: DialogMode,
    revision: u64,
    displayed: Option<projection::DisplayedDialog>,
    projected_key: Option<projection_key::ProjectionKey>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum DialogMode {
    #[default]
    Filename,
    Markdown,
}

impl DialogMode {
    fn target(self) -> KucDialogTarget {
        match self {
            Self::Filename => FilenameDialogSession::mode_target(),
            Self::Markdown => WorkspaceMarkdownDialogSession::mode_target(),
        }
    }

    fn from_target(target: &KucDialogTarget) -> Result<Self, WorkspaceDialogError> {
        [Self::Filename, Self::Markdown]
            .into_iter()
            .find(|mode| mode.target() == *target)
            .ok_or(WorkspaceDialogError::UnknownMode)
    }
}

impl WorkspaceSearchDialog {
    pub(crate) fn validate_frame(
        &self,
        events: &[katana_ui_core::egui::text_command_surface::SelectionDialogEvent],
    ) -> Result<(), WorkspaceDialogError> {
        self.plan(events).map(|_| ())
    }

    pub fn clear_workspace_results(&mut self) {
        self.filename.clear_workspace_results();
        self.markdown.clear_workspace_results();
        self.displayed = None;
        self.projected_key = None;
    }
}

#[cfg(test)]
mod tests;
