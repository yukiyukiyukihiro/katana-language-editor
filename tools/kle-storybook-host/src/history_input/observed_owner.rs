use super::HistoryInputDocument;
use crate::host::{FunctionalEditorHost, HostError, State};
use crate::host_history::{HistoryBinding, HistoryOwner, HistoryTransitionError};
use katana_language_editor::editing::DocumentSnapshot;
use katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot;
use uuid::Uuid;

impl FunctionalEditorHost {
    pub fn history_document_id(&self) -> Uuid {
        self.document_identity
    }

    /// rootは呼出し側が所有するretained-rootの寿命を表す。
    pub fn history_binding(&self, root: Uuid) -> HistoryBinding {
        HistoryBinding {
            document: self.document_identity,
            root,
        }
    }

    pub fn observe_history_before(
        &self,
        time: f64,
        binding: HistoryBinding,
        ui: KucUiSelectionSnapshot,
    ) -> Result<(), HostError> {
        self.observe_history(time, binding, ui, None)
    }

    pub fn observe_history_after(
        &self,
        time: f64,
        binding: HistoryBinding,
        ui: KucUiSelectionSnapshot,
        raw: &HistoryInputDocument,
    ) -> Result<(), HostError> {
        self.observe_history(time, binding, ui, Some(raw))
    }

    fn observe_history(
        &self,
        time: f64,
        binding: HistoryBinding,
        ui: KucUiSelectionSnapshot,
        raw: Option<&HistoryInputDocument>,
    ) -> Result<(), HostError> {
        if binding.document != self.document_identity {
            return Err(HistoryOwner::map_error(
                HistoryTransitionError::BindingMismatch,
            ));
        }
        let shared = self.shared();
        let mut state = shared
            .try_borrow_mut()
            .map_err(|_| HostError::StateBorrowConflict)?;
        state.check_history_restore()?;
        /* WHY: 移行と時刻・binding検証の失敗で実履歴を失わない。 */
        let mut candidate = state.clone();
        HistoryObservationFeeder::feed(&mut candidate, time, binding, ui, raw)?;
        *state = candidate;
        Ok(())
    }
}

pub(crate) struct HistoryObservationFeeder;

impl HistoryObservationFeeder {
    pub(crate) fn idle(
        state: &mut State,
        observation: super::HistoryObservation,
    ) -> Result<(), HostError> {
        let (before, after) = observation.idle_snapshots()?;
        state.check_history_restore()?;
        if state.history_input_document.is_some() {
            return Err(HostError::PendingHistoryInput);
        }
        if before.is_none() && after.is_none() {
            return Ok(());
        }
        let mut next = state.clone();
        let raw = HistoryInputDocument::presented(next.snapshot.clone());
        for (ui, raw) in [(before, None), (after, Some(&raw))] {
            if let Some(ui) = ui {
                Self::feed(&mut next, observation.time, observation.binding, ui, raw)?;
            }
        }
        *state = next;
        Ok(())
    }

    pub(crate) fn feed(
        candidate: &mut State,
        time: f64,
        binding: HistoryBinding,
        ui: KucUiSelectionSnapshot,
        raw: Option<&HistoryInputDocument>,
    ) -> Result<(), HostError> {
        let live = candidate.snapshot.clone();
        validate_initial_after(&candidate.history, &live, raw)?;
        let history = candidate.history.observed(&live, binding, ui.clone())?;
        match raw {
            Some(raw) => history.observe_after(time, raw, &live, binding, ui),
            None => history.observe_before(time, &live, binding, ui),
        }
        .map_err(HistoryOwner::map_error)
    }
}

fn validate_initial_after(
    history: &HistoryOwner,
    live: &DocumentSnapshot,
    raw: Option<&HistoryInputDocument>,
) -> Result<(), HostError> {
    if matches!(history, HistoryOwner::Direct(_))
        && raw.is_some_and(|raw| raw.text() != live.text() || raw.selection() != live.selection())
    {
        return Err(HistoryOwner::map_error(
            HistoryTransitionError::MissingObservation,
        ));
    }
    Ok(())
}
