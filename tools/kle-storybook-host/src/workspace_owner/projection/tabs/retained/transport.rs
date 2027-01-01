use super::RetainedTabSession;
use super::drag_catalog::IssuedDragCatalog;
use super::relay::{DispatchGuard, RelayFailure};
use crate::{TabDragAdmission, WorkspaceTabDragCheckpoint};
use crate::{WorkspaceAppOwner, WorkspaceTabRejection};
use katana_ui_core::egui::text_command_surface::{
    TabStripInlineRenameStarted, TabStripProposal, TabStripProposalBatch,
    TabStripProposalOperation, TabStripProposalOrigin, TabStripProposalPort,
    TabStripProposalPortError,
};
use std::{cell::Cell, rc::Rc};

mod validation;
use validation::DeliveryValidationFailure;

pub(super) struct LeasePort {
    pub(super) session: Rc<RetainedTabSession>,
    pub(super) revision: u64,
    pub(super) request: uuid::Uuid,
    pub(super) issued: IssuedDragCatalog,
    pub(super) drag_used: bool,
    pub(super) admission: Option<TabDragAdmission<WorkspaceTabDragCheckpoint>>,
    pub(super) checkpoint: Option<WorkspaceTabDragCheckpoint>,
    pub(super) source: Option<(usize, bool)>,
    pub(super) activity: Option<Rc<Cell<bool>>>,
}

impl LeasePort {
    pub(super) fn new(
        session: Rc<RetainedTabSession>,
        revision: u64,
        request: uuid::Uuid,
        issued: IssuedDragCatalog,
    ) -> Self {
        Self {
            session,
            revision,
            request,
            issued,
            drag_used: false,
            admission: None,
            checkpoint: None,
            source: None,
            activity: None,
        }
    }

    pub(super) fn validate(
        &self,
        owner: &WorkspaceAppOwner,
        deferred: bool,
    ) -> Result<(), DeliveryValidationFailure> {
        let current = self
            .session
            .checked_matches_owner(owner)
            .map_err(DeliveryValidationFailure::Fault)?;
        if !current || (!deferred && owner.projection.revision != self.revision) {
            return Err(DeliveryValidationFailure::Rejected(
                WorkspaceTabRejection::OldProjection,
            ));
        }
        Ok(())
    }

    fn validate_delivery(&self, deferred: bool) -> Result<(), DeliveryValidationFailure> {
        let owner = self
            .session
            .owner
            .upgrade()
            .ok_or(DeliveryValidationFailure::Rejected(
                WorkspaceTabRejection::OwnerDropped,
            ))?;
        let owner = owner.try_borrow().map_err(|_| {
            DeliveryValidationFailure::Fault(crate::WorkspaceProjectionError::OwnerBorrow)
        })?;
        self.validate(&owner, deferred)
    }

    fn validate_request(&self) -> Result<(), TabStripProposalPortError> {
        self.validate_delivery(true)
            .map_err(|error| self.record_validation_failure(error))?;
        let owner = self
            .session
            .owner
            .upgrade()
            .ok_or(TabStripProposalPortError::Rejected)?;
        let owner = owner.try_borrow().map_err(|_| {
            self.record_delivery_fault(crate::WorkspaceProjectionError::OwnerBorrow)
        })?;
        if owner.inline_rename_request_generation != self.request {
            return Err(
                self.record_validation_failure(DeliveryValidationFailure::Rejected(
                    WorkspaceTabRejection::OldProjection,
                )),
            );
        }
        Ok(())
    }
}

impl TabStripProposalPort for LeasePort {
    fn accepts_proposal_batches(&self) -> bool {
        true
    }

    fn forward_proposal_batch(
        &mut self,
        batch: TabStripProposalBatch,
    ) -> Result<(), TabStripProposalPortError> {
        if let Some(activity) = &self.activity {
            activity.set(true);
        }
        let session = Rc::clone(&self.session);
        let _guard = DispatchGuard::enter(&session.dispatching)
            .map_err(|error| self.record_delivery_fault(error))?;
        self.validate_delivery(true)
            .map_err(|error| self.record_validation_failure(error))?;
        let proposals = batch
            .into_proposals()
            .into_iter()
            .map(|proposal| {
                session.relay(proposal).map_err(|error| match error {
                    RelayFailure::Rejected(error) => error,
                    RelayFailure::Fault(error) => self.record_delivery_fault(error),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.with_current_port(|port| super::super::batch::forward(port, proposals))
    }

    fn inline_rename_started(
        &mut self,
        receipt: TabStripInlineRenameStarted,
    ) -> Result<(), TabStripProposalPortError> {
        if let Some(activity) = &self.activity {
            activity.set(true);
        }
        self.validate_request()?;
        self.with_current_port(|port| port.inline_rename_started(receipt))
    }

    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        if let Some(activity) = &self.activity {
            activity.set(true);
        }
        let session = Rc::clone(&self.session);
        let _guard = DispatchGuard::enter(&session.dispatching)
            .map_err(|error| self.record_delivery_fault(error))?;
        let proposal = session.relay(proposal).map_err(|error| match error {
            RelayFailure::Rejected(error) => error,
            RelayFailure::Fault(error) => self.record_delivery_fault(error),
        })?;
        let correlation = proposal.correlation();
        let origin = proposal.origin();
        let operation = proposal.into_operation();
        if matches!(
            &operation,
            TabStripProposalOperation::StartDrag(_)
                | TabStripProposalOperation::FinishDrag { .. }
                | TabStripProposalOperation::CancelDrag
        ) {
            return self.forward_drag(correlation, origin, operation);
        }
        self.forward_ordinary(correlation, origin, operation)
    }
}

impl LeasePort {
    fn forward_ordinary(
        &self,
        correlation: katana_ui_core::egui::text_command_surface::TabStripCorrelation,
        origin: Option<TabStripProposalOrigin>,
        operation: TabStripProposalOperation,
    ) -> Result<(), TabStripProposalPortError> {
        let deferred = origin == Some(TabStripProposalOrigin::GroupPopup)
            && matches!(&operation, TabStripProposalOperation::RenameGroup { .. });
        if let Err(reason) = self.validate_delivery(deferred) {
            return Err(self.record_validation_failure(reason));
        }
        self.with_current_port(|port| port.forward_operation(correlation, origin, operation))
    }
}
