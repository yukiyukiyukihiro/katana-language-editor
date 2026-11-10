use super::LeaseFactory;
use crate::search_navigation::{ScrollBinding, delivery::ProjectionDelivery};
use crate::{
    effects::HostEffectApplier,
    host::{HostError, State},
};
use std::cell::RefCell;

impl LeaseFactory<'_> {
    pub(super) fn prepare_standalone(&self, revision: u64) -> Result<(), HostError> {
        let state = self.host.shared();
        let current = state
            .try_borrow()
            .map_err(|_| HostError::StateBorrowConflict)?;
        let matches = current.latest_projection_revision == revision;
        drop(current);
        if matches {
            let errors = self.host.effect_error_slot();
            let _notice = errors
                .try_borrow()
                .map_err(|_| HostError::StateBorrowConflict)?;
            HostEffectApplier::prepare_projection(&state, revision, ScrollBinding::Standalone)?;
        }
        Ok(())
    }

    pub(super) fn projection_delivery(
        state: &RefCell<State>,
    ) -> Result<ProjectionDelivery, HostError> {
        Ok(state
            .try_borrow()
            .map_err(|_| HostError::StateBorrowConflict)?
            .search_navigation
            .delivery_view())
    }
}
