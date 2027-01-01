use crate::{HistoryBinding, HostError};
use katana_ui_core::egui::text_command_surface::{
    KucUiSelectionAvailability, KucUiSelectionObservation, KucUiSelectionPhase,
    KucUiSelectionSnapshot,
};

type IdleSnapshots = (
    Option<KucUiSelectionSnapshot>,
    Option<KucUiSelectionSnapshot>,
);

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

    pub(crate) fn idle_snapshots(&self) -> Result<IdleSnapshots, HostError> {
        if self.before.phase() != KucUiSelectionPhase::BeforeInput
            || self.after.phase() != KucUiSelectionPhase::AfterInput
            || self.before.frame_number() != self.after.frame_number()
        {
            return Err(HostError::InvalidHistoryObservation);
        }
        Ok((
            self.before.snapshot().cloned(),
            self.after.snapshot().cloned(),
        ))
    }

    pub(crate) fn has_idle_snapshot(&self) -> bool {
        self.idle_snapshots()
            .is_ok_and(|(before, after)| before.is_some() || after.is_some())
    }

    pub(crate) fn isolated_before(&self) -> Result<KucUiSelectionSnapshot, HostError> {
        if self.before.phase() != KucUiSelectionPhase::BeforeInput
            || self.after.phase() != KucUiSelectionPhase::AfterInput
            || self.before.frame_number() != self.after.frame_number()
            || self.before.availability() != KucUiSelectionAvailability::FocusedEditable
        {
            return Err(HostError::InvalidHistoryObservation);
        }
        let before = self
            .before
            .snapshot()
            .cloned()
            .ok_or(HostError::InvalidHistoryObservation)?;
        match (self.after.availability(), self.after.snapshot()) {
            (KucUiSelectionAvailability::FocusedEditable, Some(_))
            | (KucUiSelectionAvailability::Unfocused, None) => Ok(before),
            _ => Err(HostError::InvalidHistoryObservation),
        }
    }

    pub(crate) fn observation_identity(&self) -> String {
        format!(
            "before={:?}/{}:{:?}; after={:?}/{}:{:?}",
            self.before.phase(),
            self.before.frame_number(),
            self.before.availability(),
            self.after.phase(),
            self.after.frame_number(),
            self.after.availability()
        )
    }
}
