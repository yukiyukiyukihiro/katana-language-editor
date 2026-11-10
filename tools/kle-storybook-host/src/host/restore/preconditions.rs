use super::super::{HostError, State};
use crate::host_history::{HistoryBinding, HistoryTransitionError};
use katana_language_editor::HostProjectionProvider;
use katana_language_editor_egui::EguiTextCommandSurfaceEditor;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease as ProjectionLease, KucUiSelectionSnapshot,
};

pub(super) fn validate_restore_source(
    document: uuid::Uuid,
    state: &State,
    binding: HistoryBinding,
) -> Result<(), HostError> {
    if binding.document != document {
        return Err(HostError::History(HistoryTransitionError::BindingMismatch));
    }
    state.check_history_restore()?;
    if state.history_input_document.is_some() {
        return Err(HostError::PendingHistoryInput);
    }
    state
        .history
        .next_stable_observation_time(&state.snapshot, binding)?;
    Ok(())
}

pub(super) fn genuine_before<Provider>(
    editor: &EguiTextCommandSurfaceEditor<Provider>,
) -> Result<KucUiSelectionSnapshot, HostError>
where
    Provider: HostProjectionProvider<Lease = ProjectionLease>,
{
    editor
        .ui_selection_before_input()
        .snapshot()
        .cloned()
        .ok_or(HostError::History(
            HistoryTransitionError::MissingObservation,
        ))
}

pub(super) fn next_projection_revision(state: &State) -> Result<u64, HostError> {
    state
        .latest_projection_revision
        .checked_add(1)
        .ok_or(HostError::RevisionOverflow)
}
