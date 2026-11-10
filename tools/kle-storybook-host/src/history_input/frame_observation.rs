use crate::{HistoryBinding, HostError};
use katana_ui_core::egui::text_command_surface::{
    KucUiSelectionObservation, KucUiSelectionPhase, KucUiSelectionSnapshot,
};

#[derive(Debug)]
pub(crate) struct HistoryObservation {
    pub(crate) time: f64,
    pub(crate) binding: HistoryBinding,
    before: KucUiSelectionObservation,
    after: KucUiSelectionObservation,
}

impl HistoryObservation {
    pub(crate) fn new(
        time: f64,
        binding: HistoryBinding,
        before: KucUiSelectionObservation,
        after: KucUiSelectionObservation,
    ) -> Self {
        Self {
            time,
            binding,
            before,
            after,
        }
    }

    pub(crate) fn snapshots(
        &self,
    ) -> Result<(KucUiSelectionSnapshot, KucUiSelectionSnapshot), HostError> {
        if self.before.phase() != KucUiSelectionPhase::BeforeInput
            || self.after.phase() != KucUiSelectionPhase::AfterInput
            || self.before.frame_number() != self.after.frame_number()
        {
            return Err(HostError::InvalidHistoryObservation);
        }
        let before = self
            .before
            .snapshot()
            .ok_or(HostError::InvalidHistoryObservation)?;
        let after = self
            .after
            .snapshot()
            .ok_or(HostError::InvalidHistoryObservation)?;
        Ok((before.clone(), after.clone()))
    }
}
