use super::{actions::WorkspaceMarkdownHistoryActions, projection};
use crate::{
    WorkspaceMarkdownDialogSession, WorkspaceMarkdownSearchInput, WorkspaceMarkdownSearchOutcome,
    WorkspaceMarkdownSearchTrigger, WorkspaceSearchSnapshot,
};
use katana_language_editor::search::SearchError;
use katana_ui_core::egui::text_command_surface::{
    KucDialogTarget, SelectionDialogEvent, SelectionDialogOperation,
};

#[derive(Debug, thiserror::Error)]
pub enum WorkspaceMarkdownHistoryError {
    #[error("history event revision does not match the projection")]
    StaleRevision { expected: u64, received: u64 },
    #[error("unknown markdown history mode")]
    UnknownMode,
    #[error("unknown markdown history target")]
    UnknownTarget,
    #[error("unsupported markdown history operation")]
    UnsupportedOperation,
    #[error("markdown history row index exceeds u64")]
    RowOverflow,
    #[error(transparent)]
    Search(#[from] SearchError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceMarkdownHistoryOutcome {
    Selected(WorkspaceMarkdownSearchOutcome),
    Removed,
    Cleared,
}

impl WorkspaceMarkdownDialogSession {
    pub(crate) fn validate_history_event(
        event: &SelectionDialogEvent,
        actions: &WorkspaceMarkdownHistoryActions,
        expected_revision: u64,
    ) -> Result<(), WorkspaceMarkdownHistoryError> {
        validate_event(event, actions, expected_revision).map(|_| ())
    }

    pub fn project_history(
        &self,
        revision: u64,
    ) -> Result<super::WorkspaceMarkdownHistoryProjection, WorkspaceMarkdownHistoryError> {
        projection::project(self.search.history(), revision)
    }

    pub fn apply_history_event(
        &mut self,
        event: &SelectionDialogEvent,
        actions: &WorkspaceMarkdownHistoryActions,
        expected_revision: u64,
        workspace: Option<&WorkspaceSearchSnapshot>,
    ) -> Result<WorkspaceMarkdownHistoryOutcome, WorkspaceMarkdownHistoryError> {
        let operation = validate_event(event, actions, expected_revision)?;
        apply_validated_event(self, operation, workspace)
    }
}

enum ValidatedHistoryOperation<'a> {
    Selected(&'a str),
    Deleted(&'a str),
    Cleared,
}

fn validate_event<'a>(
    event: &'a SelectionDialogEvent,
    actions: &'a WorkspaceMarkdownHistoryActions,
    expected_revision: u64,
) -> Result<ValidatedHistoryOperation<'a>, WorkspaceMarkdownHistoryError> {
    validate_revision(actions.revision, event.revision, expected_revision)?;
    match &event.operation {
        SelectionDialogOperation::HistorySelected { mode, target } => {
            validate_mode(mode)?;
            Ok(ValidatedHistoryOperation::Selected(resolve_target(
                actions, target,
            )?))
        }
        SelectionDialogOperation::HistoryDeleted { mode, target } => {
            validate_mode(mode)?;
            Ok(ValidatedHistoryOperation::Deleted(resolve_target(
                actions, target,
            )?))
        }
        SelectionDialogOperation::HistoryCleared { mode } => {
            validate_mode(mode)?;
            Ok(ValidatedHistoryOperation::Cleared)
        }
        _ => Err(WorkspaceMarkdownHistoryError::UnsupportedOperation),
    }
}

fn apply_validated_event(
    session: &mut WorkspaceMarkdownDialogSession,
    operation: ValidatedHistoryOperation<'_>,
    workspace: Option<&WorkspaceSearchSnapshot>,
) -> Result<WorkspaceMarkdownHistoryOutcome, WorkspaceMarkdownHistoryError> {
    match operation {
        ValidatedHistoryOperation::Selected(term) => {
            let outcome = session.search.update(
                WorkspaceMarkdownSearchInput {
                    query: term,
                    options: session.options,
                    workspace,
                },
                WorkspaceMarkdownSearchTrigger::HistorySelected,
            )?;
            session.query = term.to_owned();
            Ok(WorkspaceMarkdownHistoryOutcome::Selected(outcome))
        }
        ValidatedHistoryOperation::Deleted(term) => {
            session.search.remove_history(term);
            Ok(WorkspaceMarkdownHistoryOutcome::Removed)
        }
        ValidatedHistoryOperation::Cleared => {
            session.search.clear_history();
            Ok(WorkspaceMarkdownHistoryOutcome::Cleared)
        }
    }
}

fn validate_revision(
    projection_revision: u64,
    received: u64,
    expected: u64,
) -> Result<(), WorkspaceMarkdownHistoryError> {
    if projection_revision != expected {
        return Err(WorkspaceMarkdownHistoryError::StaleRevision {
            expected,
            received: projection_revision,
        });
    }
    if received != expected {
        return Err(WorkspaceMarkdownHistoryError::StaleRevision { expected, received });
    }
    Ok(())
}

fn validate_mode(mode: &KucDialogTarget) -> Result<(), WorkspaceMarkdownHistoryError> {
    if mode == &WorkspaceMarkdownDialogSession::mode_target() {
        Ok(())
    } else {
        Err(WorkspaceMarkdownHistoryError::UnknownMode)
    }
}

fn resolve_target<'a>(
    actions: &'a WorkspaceMarkdownHistoryActions,
    target: &KucDialogTarget,
) -> Result<&'a str, WorkspaceMarkdownHistoryError> {
    actions
        .targets
        .iter()
        .find_map(|(known, term)| (known == target).then_some(term.as_str()))
        .ok_or(WorkspaceMarkdownHistoryError::UnknownTarget)
}
