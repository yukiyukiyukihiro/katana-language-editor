use super::LeasePort;
use crate::workspace_owner::pending_tab_action::PendingReorder;
use crate::workspace_owner::projection::tabs::arbitration;
use crate::{
    TabDragReorder, TabDragTerminal, WorkspaceAppOwner, WorkspaceTabOutcome, WorkspaceTabRejection,
};
use katana_ui_core::egui::text_command_surface::{TabStripProposalPortError, TabStripTabPlacement};
use std::rc::Rc;

impl LeasePort {
    pub(super) fn finish_drag(
        &mut self,
        committed: bool,
        destination: Option<TabStripTabPlacement>,
    ) -> Result<(), TabStripProposalPortError> {
        let Some(owner_ref) = self.session.owner.upgrade() else {
            return self.revoke_drag();
        };
        let mut owner = owner_ref.try_borrow_mut().map_err(|_| {
            self.record_delivery_fault(crate::WorkspaceProjectionError::OwnerBorrow)
        })?;
        if !self.session_is_current(&owner)? {
            return self.revoke_drag();
        }
        if !self.checkpoint_is_current(&owner)? {
            return self.revoke_drag();
        }
        self.finish_valid(&mut owner, committed, destination)
    }

    fn session_is_current(
        &self,
        owner: &WorkspaceAppOwner,
    ) -> Result<bool, TabStripProposalPortError> {
        let cut = self
            .admission
            .as_ref()
            .ok_or(TabStripProposalPortError::Rejected)?
            .cut();
        let same = owner
            .projection
            .retained_tabs
            .as_ref()
            .is_some_and(|session| Rc::ptr_eq(session, &self.session));
        Ok(self.session.active.get() && same && owner.last_accepted_tab_drag_cut == Some(cut))
    }

    fn checkpoint_is_current(
        &self,
        owner: &WorkspaceAppOwner,
    ) -> Result<bool, TabStripProposalPortError> {
        let Some(checkpoint) = self.checkpoint.as_ref() else {
            return Err(TabStripProposalPortError::Rejected);
        };
        let current = match checkpoint.matches_owner(owner, self.session.root) {
            Ok(current) => current,
            Err(error) => {
                self.session
                    .outcomes
                    .record(WorkspaceTabOutcome::Fault(error));
                return Err(TabStripProposalPortError::Rejected);
            }
        };
        let authorized = self
            .session
            .authorizes_action(owner, self.session.identity)
            .map_err(|error| self.record_delivery_fault(error))?;
        Ok(current && authorized)
    }

    fn finish_valid(
        &mut self,
        owner: &mut WorkspaceAppOwner,
        committed: bool,
        destination: Option<TabStripTabPlacement>,
    ) -> Result<(), TabStripProposalPortError> {
        let admission = self
            .admission
            .as_mut()
            .ok_or(TabStripProposalPortError::Rejected)?;
        let cut = admission.cut();
        let checkpoint = match admission.finish(cut, self.checkpoint.as_ref()) {
            Ok(TabDragTerminal::Ready(checkpoint)) => checkpoint,
            _ => return self.reject_drag(WorkspaceTabRejection::OperationNotOffered),
        };
        if !committed || destination.is_none() {
            self.session.outcomes.record(WorkspaceTabOutcome::Unchanged);
            return Ok(());
        }
        let Some(boundary) = destination
            .as_ref()
            .and_then(|placement| self.issued.boundary(placement))
        else {
            return self.reject_drag(WorkspaceTabRejection::OperationNotOffered);
        };
        self.resolve_reorder(owner, checkpoint, cut, boundary)
    }

    fn resolve_reorder(
        &self,
        owner: &mut WorkspaceAppOwner,
        checkpoint: crate::WorkspaceTabDragCheckpoint,
        cut: uuid::Uuid,
        boundary: usize,
    ) -> Result<(), TabStripProposalPortError> {
        let Some((source, virtual_path)) = self.source else {
            return self.reject_drag(WorkspaceTabRejection::UnknownTarget);
        };
        let documents = owner_document_paths(owner);
        let plan = TabDragReorder::resolve(
            &documents,
            owner.context.groups.groups(),
            &self.issued.visible_raw(),
            source,
            boundary,
            virtual_path,
        );
        match plan {
            Ok(Some(plan)) => self.queue_reorder(owner, checkpoint, cut, plan),
            Ok(None) => {
                self.session.outcomes.record(WorkspaceTabOutcome::Unchanged);
                Ok(())
            }
            Err(_) => self.reject_drag(WorkspaceTabRejection::UnknownTarget),
        }
    }

    fn queue_reorder(
        &self,
        owner: &mut WorkspaceAppOwner,
        checkpoint: crate::WorkspaceTabDragCheckpoint,
        cut: uuid::Uuid,
        plan: TabDragReorder,
    ) -> Result<(), TabStripProposalPortError> {
        let old = owner.pending_tab_action.clone();
        owner.queue_tab_reorder(PendingReorder {
            checkpoint,
            cut,
            authorization: self.session.identity,
            root: self.session.root,
            plan,
        });
        let outcome = arbitration::resolve(
            owner,
            old,
            crate::workspace_owner::pending_tab_action::TabActionPhase::Drag,
            WorkspaceTabOutcome::ReorderQueued,
        );
        self.session.outcomes.record(outcome);
        Ok(())
    }
}

fn owner_document_paths(owner: &WorkspaceAppOwner) -> Vec<std::path::PathBuf> {
    owner
        .coordinator
        .registry_for_owner()
        .owner_documents()
        .into_iter()
        .map(|document| document.path)
        .collect()
}
