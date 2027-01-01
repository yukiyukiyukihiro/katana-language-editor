use crate::WorkspaceContentOptions;
use crate::search_dialog_event::SearchDialogEventOps;
use crate::search_dialog_option::SearchDialogOption;
use katana_language_editor::search::SearchError;
use katana_ui_core::egui::text_command_surface::{
    KucDialogTarget, SelectionDialogEvent, SelectionDialogOperation,
};

#[derive(Debug, thiserror::Error)]
pub enum WorkspaceMarkdownDialogError {
    #[error("selection dialog event revision does not match the displayed revision")]
    StaleRevision { expected: u64, received: u64 },
    #[error("unknown markdown dialog mode")]
    UnknownMode,
    #[error("unknown markdown search option")]
    UnknownOption,
    #[error("unsupported markdown dialog operation")]
    UnsupportedOperation,
    #[error(transparent)]
    Search(#[from] SearchError),
}

pub(super) enum ValidatedInput {
    Query(String),
    Option(SearchDialogOption, bool),
    Submit,
}

pub(super) fn validate_events(
    events: &[SelectionDialogEvent],
    expected_revision: u64,
) -> Result<Vec<ValidatedInput>, WorkspaceMarkdownDialogError> {
    events
        .iter()
        .map(|event| validate_event(event, expected_revision))
        .collect::<Result<Vec<_>, _>>()
}

fn validate_event(
    event: &SelectionDialogEvent,
    expected_revision: u64,
) -> Result<ValidatedInput, WorkspaceMarkdownDialogError> {
    if event.revision != expected_revision {
        return Err(WorkspaceMarkdownDialogError::StaleRevision {
            expected: expected_revision,
            received: event.revision,
        });
    }
    validate_operation(&event.operation)
}

fn validate_operation(
    operation: &SelectionDialogOperation,
) -> Result<ValidatedInput, WorkspaceMarkdownDialogError> {
    if let Some(mode) = SearchDialogEventOps::operation_mode(operation) {
        validate_mode(mode)?;
    }
    match operation {
        SelectionDialogOperation::QueryChanged { value, .. } => {
            Ok(ValidatedInput::Query(value.clone()))
        }
        SelectionDialogOperation::OptionChanged {
            option, selected, ..
        } => {
            let option = SearchDialogOption::from_target(option)
                .ok_or(WorkspaceMarkdownDialogError::UnknownOption)?;
            Ok(ValidatedInput::Option(option, *selected))
        }
        SelectionDialogOperation::SearchRequested { .. } => Ok(ValidatedInput::Submit),
        _ => Err(WorkspaceMarkdownDialogError::UnsupportedOperation),
    }
}

fn validate_mode(mode: &KucDialogTarget) -> Result<(), WorkspaceMarkdownDialogError> {
    if mode == &super::WorkspaceMarkdownDialogSession::mode_target() {
        Ok(())
    } else {
        Err(WorkspaceMarkdownDialogError::UnknownMode)
    }
}

pub(super) fn apply_option(
    options: WorkspaceContentOptions,
    option: SearchDialogOption,
    selected: bool,
) -> WorkspaceContentOptions {
    match option {
        SearchDialogOption::MatchCase => options.with_case_sensitive(selected),
        SearchDialogOption::MatchWord => options.with_whole_word(selected),
        SearchDialogOption::UseRegex => options.with_regex(selected),
    }
}
