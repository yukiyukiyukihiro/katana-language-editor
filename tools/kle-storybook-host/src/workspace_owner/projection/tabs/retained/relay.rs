use super::RetainedTabSession;
use crate::WorkspaceProjectionError;
use katana_ui_core::egui::text_command_surface::{
    TabStripProposal, TabStripProposalPort, TabStripProposalPortError,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

pub(super) struct ProposalRelay(pub Rc<RefCell<Option<TabStripProposal>>>);

impl TabStripProposalPort for ProposalRelay {
    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        let mut slot = self
            .0
            .try_borrow_mut()
            .map_err(|_| TabStripProposalPortError::Rejected)?;
        if slot.is_some() {
            return Err(TabStripProposalPortError::Rejected);
        }
        *slot = Some(proposal);
        Ok(())
    }
}

pub(super) struct DispatchGuard<'a>(&'a Cell<bool>);

pub(super) enum RelayFailure {
    Rejected(TabStripProposalPortError),
    Fault(WorkspaceProjectionError),
}

impl<'a> DispatchGuard<'a> {
    pub(super) fn enter(active: &'a Cell<bool>) -> Result<Self, WorkspaceProjectionError> {
        if active.replace(true) {
            return Err(WorkspaceProjectionError::TabDispatchReentry);
        }
        Ok(Self(active))
    }
}

impl Drop for DispatchGuard<'_> {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

impl RetainedTabSession {
    pub(super) fn relay(
        &self,
        proposal: TabStripProposal,
    ) -> Result<TabStripProposal, RelayFailure> {
        self.clear_relay_before_delivery()?;
        let result = self
            .proposals
            .try_borrow_mut()
            .map_err(|_| RelayFailure::Fault(WorkspaceProjectionError::TabRelayBorrow))?
            .forward_once(proposal);
        let recovered = self
            .mailbox
            .try_borrow_mut()
            .map_err(|_| RelayFailure::Fault(WorkspaceProjectionError::TabRelayBorrow))?
            .take();
        result.map_err(RelayFailure::Rejected)?;
        recovered.ok_or(RelayFailure::Fault(
            WorkspaceProjectionError::MissingTabRelayProposal,
        ))
    }

    fn clear_relay_before_delivery(&self) -> Result<(), RelayFailure> {
        let mut slot = self
            .mailbox
            .try_borrow_mut()
            .map_err(|_| RelayFailure::Fault(WorkspaceProjectionError::TabRelayBorrow))?;
        if slot.take().is_some() {
            return Err(RelayFailure::Fault(
                WorkspaceProjectionError::TabRelayOccupied,
            ));
        }
        Ok(())
    }
}
