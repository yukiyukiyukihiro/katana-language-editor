use super::{DialogMode, WorkspaceDialogError, WorkspaceSearchDialog, projection::DisplayedDialog};
use crate::{FilenameDialogSession, WorkspaceMarkdownDialogSession};
use katana_ui_core::egui::text_command_surface::{SelectionDialogEvent, SelectionDialogOperation};
use std::path::PathBuf;

pub(super) struct FramePlan {
    pub filename: Vec<SelectionDialogEvent>,
    pub markdown: Vec<SelectionDialogEvent>,
    pub actions: Vec<DialogAction>,
    terminal: bool,
    pub active_mode: DialogMode,
}

pub(super) enum DialogAction {
    Mode(DialogMode),
    History(SelectionDialogEvent),
    Filename(Option<PathBuf>),
    Markdown(PathBuf, usize),
    Close,
}

impl WorkspaceSearchDialog {
    pub(super) fn plan(
        &self,
        events: &[SelectionDialogEvent],
    ) -> Result<FramePlan, WorkspaceDialogError> {
        let displayed = self
            .displayed
            .as_ref()
            .ok_or(WorkspaceDialogError::MissingProjection)?;
        if !displayed.open {
            return Err(WorkspaceDialogError::Closed);
        }
        let mut plan = FramePlan {
            filename: Vec::new(),
            markdown: Vec::new(),
            actions: Vec::new(),
            terminal: false,
            active_mode: displayed.active_mode,
        };
        for event in events {
            validate_event(displayed, event, &mut plan)?;
        }
        FilenameDialogSession::validate_input_frame(&plan.filename, displayed.revision)?;
        WorkspaceMarkdownDialogSession::validate_input_frame(&plan.markdown, displayed.revision)?;
        Ok(plan)
    }
}

fn validate_event(
    displayed: &DisplayedDialog,
    event: &SelectionDialogEvent,
    plan: &mut FramePlan,
) -> Result<(), WorkspaceDialogError> {
    validate_event_header(displayed, event, plan.terminal)?;
    let mode = crate::search_dialog_event::SearchDialogEventOps::operation_mode(&event.operation)
        .map(DialogMode::from_target)
        .transpose()?;
    validate_active_mode(plan, mode, &event.operation)?;
    if is_input(&event.operation) {
        match mode.ok_or(WorkspaceDialogError::UnknownMode)? {
            DialogMode::Filename => plan.filename.push(event.clone()),
            DialogMode::Markdown => plan.markdown.push(event.clone()),
        }
        return Ok(());
    }
    let action = validate_action(displayed, event, mode)?;
    plan.terminal |= matches!(
        action,
        DialogAction::Filename(Some(_)) | DialogAction::Markdown(_, _) | DialogAction::Close
    );
    plan.actions.push(action);
    Ok(())
}

fn validate_event_header(
    displayed: &DisplayedDialog,
    event: &SelectionDialogEvent,
    terminal: bool,
) -> Result<(), WorkspaceDialogError> {
    if event.revision != displayed.revision {
        return Err(WorkspaceDialogError::StaleRevision);
    }
    if terminal
        && !matches!(
            event.operation,
            SelectionDialogOperation::Closed | SelectionDialogOperation::Cancelled
        )
    {
        return Err(WorkspaceDialogError::UnsupportedOperation);
    }
    Ok(())
}

fn validate_active_mode(
    plan: &mut FramePlan,
    mode: Option<DialogMode>,
    operation: &SelectionDialogOperation,
) -> Result<(), WorkspaceDialogError> {
    let Some(mode) = mode else {
        return Ok(());
    };
    if matches!(operation, SelectionDialogOperation::ModeChanged { .. }) {
        plan.active_mode = mode;
    } else if mode != plan.active_mode {
        return Err(WorkspaceDialogError::ModeNotActive);
    }
    Ok(())
}

fn is_input(operation: &SelectionDialogOperation) -> bool {
    matches!(
        operation,
        SelectionDialogOperation::QueryChanged { .. }
            | SelectionDialogOperation::IncludeChanged { .. }
            | SelectionDialogOperation::ExcludeChanged { .. }
            | SelectionDialogOperation::OptionChanged { .. }
            | SelectionDialogOperation::SearchRequested { .. }
    )
}

fn validate_action(
    displayed: &DisplayedDialog,
    event: &SelectionDialogEvent,
    mode: Option<DialogMode>,
) -> Result<DialogAction, WorkspaceDialogError> {
    match &event.operation {
        SelectionDialogOperation::ModeChanged { .. } => Ok(DialogAction::Mode(
            mode.ok_or(WorkspaceDialogError::UnknownMode)?,
        )),
        SelectionDialogOperation::ResultSelected { .. } => result(displayed, event, mode),
        SelectionDialogOperation::HistorySelected { .. }
        | SelectionDialogOperation::HistoryDeleted { .. }
        | SelectionDialogOperation::HistoryCleared { .. } => history(displayed, event),
        SelectionDialogOperation::Closed | SelectionDialogOperation::Cancelled => {
            Ok(DialogAction::Close)
        }
        _ => Err(WorkspaceDialogError::UnsupportedOperation),
    }
}

fn result(
    displayed: &DisplayedDialog,
    event: &SelectionDialogEvent,
    mode: Option<DialogMode>,
) -> Result<DialogAction, WorkspaceDialogError> {
    match mode.ok_or(WorkspaceDialogError::UnknownMode)? {
        DialogMode::Filename => Ok(DialogAction::Filename(
            displayed.filename.resolve_selection(event)?,
        )),
        DialogMode::Markdown => {
            let (path, line) = displayed
                .markdown
                .resolve_selection(event, displayed.revision)?;
            Ok(DialogAction::Markdown(path, line))
        }
    }
}

fn history(
    displayed: &DisplayedDialog,
    event: &SelectionDialogEvent,
) -> Result<DialogAction, WorkspaceDialogError> {
    let actions = displayed
        .history
        .as_ref()
        .ok_or(WorkspaceDialogError::HistoryNotOffered)?;
    WorkspaceMarkdownDialogSession::validate_history_event(event, actions, displayed.revision)?;
    Ok(DialogAction::History(event.clone()))
}
