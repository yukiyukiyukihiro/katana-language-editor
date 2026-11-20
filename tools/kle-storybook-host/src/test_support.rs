use crate::{FunctionalEditorHost, HostError, host::State};
use std::{cell::RefCell, rc::Rc};

const TERMINAL_ROLLBACK_BASE: u64 = u64::MAX - 2;

pub struct HistoryFaultFixture {
    state: Rc<RefCell<State>>,
}

impl HistoryFaultFixture {
    pub fn prepare_terminal_rollback_overflow(
        host: &FunctionalEditorHost,
    ) -> Result<Self, HostError> {
        let state = host.shared();
        let mut current = state
            .try_borrow_mut()
            .map_err(|_| HostError::StateBorrowConflict)?;
        if current.latest_projection_revision > TERMINAL_ROLLBACK_BASE {
            return Err(HostError::RevisionOverflow);
        }
        current.latest_projection_revision = TERMINAL_ROLLBACK_BASE;
        drop(current);
        Ok(Self { state })
    }

    pub fn latest_projection_revision(&self) -> Result<u64, HostError> {
        self.state
            .try_borrow()
            .map(|state| state.latest_projection_revision)
            .map_err(|_| HostError::StateBorrowConflict)
    }
}
