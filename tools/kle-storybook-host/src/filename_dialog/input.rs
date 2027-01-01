use super::identity::FilenameSearchOption;
use super::model::FilenameDialogSession;
use crate::filename_search::{
    FilenameFilterSnapshot, FilenameSearchInput, FilenameSearchOutcome, FilenameWorkspace,
};
use crate::search_dialog_event::SearchDialogEventOps;
use katana_ui_core::egui::text_command_surface::{
    KucDialogTarget, SelectionDialogEvent, SelectionDialogOperation,
};

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum FilenameDialogInputError {
    #[error("selection dialog event revision does not match the displayed revision")]
    StaleRevision { expected: u64, received: u64 },
    #[error("unknown filename dialog mode")]
    UnknownMode,
    #[error("unknown filename search option")]
    UnknownOption,
    #[error("unsupported filename dialog operation")]
    UnsupportedOperation,
}

#[derive(Debug)]
enum ValidatedFilenameInput {
    Query(String),
    Include(String),
    Exclude(String),
    Option(FilenameSearchOption, bool),
}

impl FilenameDialogSession {
    pub(crate) fn validate_input_frame(
        events: &[SelectionDialogEvent],
        expected_revision: u64,
    ) -> Result<(), FilenameDialogInputError> {
        validate_events(events, expected_revision).map(|_| ())
    }

    pub fn apply_input_frame(
        &mut self,
        events: &[SelectionDialogEvent],
        expected_revision: u64,
        workspace: Option<&FilenameWorkspace>,
    ) -> Result<FilenameSearchOutcome, FilenameDialogInputError> {
        let inputs = validate_events(events, expected_revision)?;
        let snapshot = FilenameFilterSnapshot::compile(&self.include, &self.exclude);
        self.apply_inputs(inputs);
        Ok(self.search.update(
            snapshot,
            FilenameSearchInput {
                query: &self.query,
                options: self.options,
                include: &self.include,
                exclude: &self.exclude,
                workspace,
            },
        ))
    }

    fn apply_inputs(&mut self, inputs: Vec<ValidatedFilenameInput>) {
        for input in inputs {
            match input {
                ValidatedFilenameInput::Query(value) => self.query = value,
                ValidatedFilenameInput::Include(value) => self.include = value,
                ValidatedFilenameInput::Exclude(value) => self.exclude = value,
                ValidatedFilenameInput::Option(option, selected) => {
                    self.apply_option(option, selected);
                }
            }
        }
    }

    fn apply_option(&mut self, option: FilenameSearchOption, selected: bool) {
        self.options = match option {
            FilenameSearchOption::MatchCase => self.options.with_case_sensitive(selected),
            FilenameSearchOption::MatchWord => self.options.with_whole_word(selected),
            FilenameSearchOption::UseRegex => self.options.with_regex(selected),
        }
    }
}

fn validate_events(
    events: &[SelectionDialogEvent],
    expected_revision: u64,
) -> Result<Vec<ValidatedFilenameInput>, FilenameDialogInputError> {
    events
        .iter()
        .map(|event| validate_event(event, expected_revision))
        .collect::<Result<Vec<_>, _>>()
        .map(|inputs| inputs.into_iter().flatten().collect())
}

fn validate_event(
    event: &SelectionDialogEvent,
    expected_revision: u64,
) -> Result<Option<ValidatedFilenameInput>, FilenameDialogInputError> {
    if event.revision != expected_revision {
        return Err(FilenameDialogInputError::StaleRevision {
            expected: expected_revision,
            received: event.revision,
        });
    }
    validate_operation(&event.operation)
}

fn validate_operation(
    operation: &SelectionDialogOperation,
) -> Result<Option<ValidatedFilenameInput>, FilenameDialogInputError> {
    let mode = SearchDialogEventOps::operation_mode(operation);
    if let Some(mode) = mode {
        validate_mode(mode)?;
    }
    match operation {
        SelectionDialogOperation::QueryChanged { value, .. } => {
            Ok(Some(ValidatedFilenameInput::Query(value.clone())))
        }
        SelectionDialogOperation::IncludeChanged { value, .. } => {
            Ok(Some(ValidatedFilenameInput::Include(value.clone())))
        }
        SelectionDialogOperation::ExcludeChanged { value, .. } => {
            Ok(Some(ValidatedFilenameInput::Exclude(value.clone())))
        }
        SelectionDialogOperation::OptionChanged {
            option, selected, ..
        } => Ok(Some(ValidatedFilenameInput::Option(
            validate_option(option)?,
            *selected,
        ))),
        SelectionDialogOperation::SearchRequested { .. } => Ok(None),
        _ => Err(FilenameDialogInputError::UnsupportedOperation),
    }
}

fn validate_mode(mode: &KucDialogTarget) -> Result<(), FilenameDialogInputError> {
    if mode == &FilenameDialogSession::mode_target() {
        Ok(())
    } else {
        Err(FilenameDialogInputError::UnknownMode)
    }
}

fn validate_option(
    option: &KucDialogTarget,
) -> Result<FilenameSearchOption, FilenameDialogInputError> {
    FilenameSearchOption::from_target(option).ok_or(FilenameDialogInputError::UnknownOption)
}
