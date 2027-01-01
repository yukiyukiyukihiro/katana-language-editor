use crate::host::{FunctionalEditorHost, HostError};
use crate::host_history::{HistoryBinding, HistoryOwner, HistoryTransitionError};

impl FunctionalEditorHost {
    /// 現在の観測履歴に対する次の安定再観測時刻を非変更で返す。
    pub fn history_next_stable_observation_time(
        &self,
        binding: HistoryBinding,
    ) -> Result<Option<f64>, HostError> {
        if binding.document != self.document_identity {
            return Err(HistoryOwner::map_error(
                HistoryTransitionError::BindingMismatch,
            ));
        }
        let shared = self.shared();
        let state = shared
            .try_borrow()
            .map_err(|_| HostError::StateBorrowConflict)?;
        state.check_history_restore()?;
        state
            .history
            .next_stable_observation_time(&state.snapshot, binding)
    }
}
