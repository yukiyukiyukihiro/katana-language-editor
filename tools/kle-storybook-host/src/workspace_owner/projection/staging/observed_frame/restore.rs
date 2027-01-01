use super::{ObservedIsolatedHistoryError, ObservedStagedDocumentFrame};
use crate::{HistoryObservation, WorkspaceLeaseProvider};
use katana_language_editor_egui::EguiTextCommandSurfaceEditor;

impl ObservedStagedDocumentFrame {
    pub fn restore_isolated_history(
        self,
        editor: &mut EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>,
    ) -> Result<(), ObservedIsolatedHistoryError> {
        let observation = HistoryObservation::new(
            self.time,
            self.binding,
            self.before,
            self.closed_kuc_opaque_frame
                .ui_selection_after_input()
                .clone(),
        );
        if !self.receipt.consumed_once() || observation.isolated_before().is_err() {
            return Err(ObservedIsolatedHistoryError::InvalidObservation);
        }
        let Ok([effect]) = <[_; 1]>::try_from(self.staging.take()?) else {
            return Err(ObservedIsolatedHistoryError::MultipleEffects);
        };
        let Some(operation) = effect.isolated_history_operation() else {
            effect.reject_staged();
            return Err(ObservedIsolatedHistoryError::NotIsolatedHistory);
        };
        effect.restore_isolated_history(observation, operation, editor)
    }
}
