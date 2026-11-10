use super::{DocumentSnapshot, HistoryBinding, HistoryTransitionError, ObservedDocumentHistory};

impl ObservedDocumentHistory {
    /// 真正な現在観測に対する再観測時刻を、coreの単一policyから取得する。
    pub fn next_stable_observation_time(
        &self,
        live: &DocumentSnapshot,
        binding: HistoryBinding,
    ) -> Result<Option<f64>, HistoryTransitionError> {
        self.validate(live, binding)?;
        self.checked_current(live)?;
        self.timeline
            .next_stable_observation_time()
            .map_err(Into::into)
    }
}
