use super::{
    EventBatch, ForwardedStandaloneInput, HistoryObservation, HostError, StandaloneHistoryError,
};
use crate::effects::HostEffectApplier;

impl ForwardedStandaloneInput<'_> {
    pub(super) fn apply_normal(
        &mut self,
        batch: EventBatch,
        observation: Option<HistoryObservation>,
        clears_error: bool,
    ) -> Result<(), StandaloneHistoryError> {
        let errors = self.host.effect_error_slot();
        let mut notice = errors
            .try_borrow_mut()
            .map_err(|_| HostError::StateBorrowConflict)?;
        let result = self.apply_result(batch, observation);
        if result.is_ok() {
            self.pending.accept();
        }
        Self::record(&mut notice, result.map_err(Into::into), clears_error)
    }

    fn apply_result(
        &self,
        batch: EventBatch,
        observation: Option<HistoryObservation>,
    ) -> Result<(), HostError> {
        match observation {
            Some(observation) => HostEffectApplier::apply_observed_standalone_batch(
                &self.host.shared(),
                self.revision,
                self.projection,
                batch,
                observation,
            ),
            None => HostEffectApplier::apply_ui_root_batch(
                &self.host.shared(),
                self.revision,
                self.projection,
                batch,
            ),
        }
    }

    fn record(
        errors: &mut Option<String>,
        result: Result<(), StandaloneHistoryError>,
        clears_error: bool,
    ) -> Result<(), StandaloneHistoryError> {
        match result {
            Ok(()) if clears_error => {
                *errors = None;
                Ok(())
            }
            Ok(()) => Ok(()),
            Err(StandaloneHistoryError::Host(error)) if error.is_handled_rejection() => {
                *errors = Some(error.to_string());
                Ok(())
            }
            Err(error) => Err(error),
        }
    }
}
