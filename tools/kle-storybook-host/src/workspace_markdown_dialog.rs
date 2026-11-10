mod history;
mod identity;
mod input;
mod model;
mod projection;

pub use history::{
    WorkspaceMarkdownHistoryActions, WorkspaceMarkdownHistoryError,
    WorkspaceMarkdownHistoryOutcome, WorkspaceMarkdownHistoryProjection,
};
pub use input::WorkspaceMarkdownDialogError;
pub use model::WorkspaceMarkdownDialogSession;
pub use projection::{
    WorkspaceMarkdownModeLabels, WorkspaceMarkdownResultSelection, WorkspaceMarkdownSelectionError,
};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod history_tests;
