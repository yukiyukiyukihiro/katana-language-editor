use super::WorkspaceProjectionError;
use crate::{WorkspaceAppOwner, WorkspaceBindingStamp};
pub(in crate::workspace_owner::projection) use catalog::TabCatalog;
#[cfg(test)]
use katana_ui_core::egui::text_command_surface::TabStripProjectionLease;
use katana_ui_core::egui::text_command_surface::{
    TabStripCorrelation, TabStripInlineRenameStarted, TabStripProposal, TabStripProposalBatch,
    TabStripProposalOperation, TabStripProposalOrigin, TabStripProposalPort,
    TabStripProposalPortError,
};
#[cfg(test)]
use std::rc::Rc;
use std::{cell::RefCell, rc::Weak};

mod arbitration;
mod batch;
mod catalog;
mod creation;
mod dispatch;
mod group_operations;
mod membership;
mod menu;
mod navigation;
mod outcomes;
mod palette;
mod presentation;
mod retained;
pub(in crate::workspace_owner::projection) use retained::PreparedTabAttachment;
pub(in crate::workspace_owner) use retained::RetainedTabSession;
#[cfg(test)]
mod tests;

pub(in crate::workspace_owner) use catalog::semantic_key::CatalogSemanticKey;

pub use outcomes::{WorkspaceTabLog, WorkspaceTabOutcome, WorkspaceTabRejection};

pub(super) struct WorkspaceTabPort {
    owner: Weak<RefCell<WorkspaceAppOwner>>,
    stamp: WorkspaceBindingStamp,
    revision: u64,
    catalog: TabCatalog,
    outcomes: WorkspaceTabLog,
}

impl WorkspaceTabPort {
    pub(super) fn prepare(
        owner: &WorkspaceAppOwner,
    ) -> Result<TabCatalog, WorkspaceProjectionError> {
        TabCatalog::new(owner).map_err(WorkspaceProjectionError::Host)
    }

    #[cfg(test)]
    pub(super) fn lease(
        owner: &Rc<RefCell<WorkspaceAppOwner>>,
        stamp: WorkspaceBindingStamp,
        revision: u64,
        catalog: TabCatalog,
        outcomes: WorkspaceTabLog,
    ) -> TabStripProjectionLease {
        let projection = catalog.presentation(revision);
        TabStripProjectionLease::new(projection).with_proposal_port(Self {
            owner: Rc::downgrade(owner),
            stamp,
            revision,
            catalog,
            outcomes,
        })
    }

    fn apply(
        &self,
        operation: TabStripProposalOperation,
        origin: Option<TabStripProposalOrigin>,
    ) -> WorkspaceTabOutcome {
        let Some(owner) = self.owner.upgrade() else {
            return WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::OwnerDropped);
        };
        let mut owner = match owner.try_borrow_mut() {
            Ok(owner) => owner,
            Err(_) => return WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::OwnerBorrow),
        };
        if owner.projection.revision != self.revision {
            return WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::OldProjection);
        }
        let stamp = match owner.binding_stamp() {
            Ok(stamp) => stamp,
            Err(error) => return WorkspaceTabOutcome::Fault(error),
        };
        if !self.stamp.same_navigation_binding(&stamp) {
            return WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::BindingChanged);
        }
        let phase = arbitration::phase(&operation, origin);
        let old_slot = owner.pending_tab_action.clone();
        let outcome = self.dispatch(&mut owner, operation);
        let outcome = arbitration::resolve(&mut owner, old_slot, phase, outcome);
        self.authorize_queued_group(&mut owner, &outcome);
        outcome
    }

    fn authorize_queued_group(&self, owner: &mut WorkspaceAppOwner, outcome: &WorkspaceTabOutcome) {
        if let WorkspaceTabOutcome::GroupQueued(action) = outcome
            && let Some(session) = owner.projection.retained_tabs.as_ref().cloned()
        {
            session.authorize_queued_group(owner, action, &self.catalog.correlation);
        }
    }
}

impl TabStripProposalPort for WorkspaceTabPort {
    fn accepts_proposal_batches(&self) -> bool {
        true
    }

    fn forward_proposal_batch(
        &mut self,
        batch: TabStripProposalBatch,
    ) -> Result<(), TabStripProposalPortError> {
        batch::forward(self, batch.into_proposals())
    }

    fn inline_rename_started(
        &mut self,
        receipt: TabStripInlineRenameStarted,
    ) -> Result<(), TabStripProposalPortError> {
        let reject = TabStripProposalPortError::Rejected;
        if receipt.correlation() != self.catalog.correlation {
            return Err(reject);
        }
        let owner = self.owner.upgrade().ok_or(reject)?;
        let mut owner = owner.try_borrow_mut().map_err(|_| reject)?;
        if owner.projection.revision != self.revision {
            return Err(reject);
        }
        let stamp = owner.binding_stamp().map_err(|_| reject)?;
        if !self.stamp.same_navigation_binding(&stamp) {
            return Err(reject);
        }
        let target = receipt.group();
        let id = self.catalog.resolve_group(&owner, &target).ok_or(reject)?;
        let requested = self.catalog.groups.iter().any(|group| {
            group.target == target
                && group.rename_offered
                && group.inline_rename_requested
                && group.name != "demo"
        });
        if !requested || !owner.clear_pending_inline_rename_group(id) {
            return Err(reject);
        }
        Ok(())
    }

    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        let correlation = proposal.correlation();
        let origin = proposal.origin();
        self.forward_operation(correlation, origin, proposal.into_operation())
    }
}

impl WorkspaceTabPort {
    fn forward_operation(
        &mut self,
        correlation: TabStripCorrelation,
        origin: Option<TabStripProposalOrigin>,
        operation: TabStripProposalOperation,
    ) -> Result<(), TabStripProposalPortError> {
        let outcome = if correlation == self.catalog.correlation {
            self.apply(operation, origin)
        } else {
            WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::WrongCorrelation)
        };
        let rejected = matches!(
            outcome,
            WorkspaceTabOutcome::Rejected(_)
                | WorkspaceTabOutcome::Fault(_)
                | WorkspaceTabOutcome::GroupQueueRejected(_)
        );
        self.outcomes.record(outcome);
        if rejected {
            Err(TabStripProposalPortError::Rejected)
        } else {
            Ok(())
        }
    }
}
