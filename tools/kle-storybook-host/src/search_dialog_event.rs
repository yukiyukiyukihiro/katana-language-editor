use katana_ui_core::egui::text_command_surface::{KucDialogTarget, SelectionDialogOperation};

pub(crate) struct SearchDialogEventOps;

impl SearchDialogEventOps {
    pub(crate) fn operation_mode(operation: &SelectionDialogOperation) -> Option<&KucDialogTarget> {
        match operation {
            SelectionDialogOperation::ModeChanged { mode }
            | SelectionDialogOperation::QueryChanged { mode, .. }
            | SelectionDialogOperation::QueryHistoryNavigated { mode, .. }
            | SelectionDialogOperation::IncludeChanged { mode, .. }
            | SelectionDialogOperation::ExcludeChanged { mode, .. }
            | SelectionDialogOperation::OptionChanged { mode, .. }
            | SelectionDialogOperation::SearchRequested { mode }
            | SelectionDialogOperation::HistorySelected { mode, .. }
            | SelectionDialogOperation::HistoryDeleted { mode, .. }
            | SelectionDialogOperation::HistoryCleared { mode }
            | SelectionDialogOperation::ResultSelected { mode, .. } => Some(mode),
            SelectionDialogOperation::Navigated { .. }
            | SelectionDialogOperation::FileSelected { .. }
            | SelectionDialogOperation::Cancelled
            | SelectionDialogOperation::Failed { .. }
            | SelectionDialogOperation::Closed => None,
        }
    }
}
