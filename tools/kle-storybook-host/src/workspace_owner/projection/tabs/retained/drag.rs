use super::transport::LeasePort;
use crate::{TabDragAdmission, TabDragTerminal, WorkspaceTabOutcome, WorkspaceTabRejection};
use katana_ui_core::egui::text_command_surface::{
    TabStripCorrelation, TabStripProposalOperation, TabStripProposalOrigin,
    TabStripProposalPortError, TabStripTabTarget,
};

mod finish;

impl LeasePort {
    pub(super) fn forward_drag(
        &mut self,
        correlation: TabStripCorrelation,
        origin: Option<TabStripProposalOrigin>,
        operation: TabStripProposalOperation,
    ) -> Result<(), TabStripProposalPortError> {
        if let TabStripProposalOperation::StartDrag(target) = operation {
            return self.start_drag(correlation, origin, &target);
        }
        if correlation != self.session.correlation
            || origin != Some(TabStripProposalOrigin::DragTerminal)
        {
            return self.reject_drag(WorkspaceTabRejection::WrongCorrelation);
        }
        match operation {
            TabStripProposalOperation::CancelDrag => self.cancel_drag(),
            TabStripProposalOperation::FinishDrag {
                committed,
                destination,
            } => self.finish_drag(committed, destination),
            _ => self.reject_drag(WorkspaceTabRejection::OperationNotOffered),
        }
    }

    fn start_drag(
        &mut self,
        correlation: TabStripCorrelation,
        origin: Option<TabStripProposalOrigin>,
        target: &TabStripTabTarget,
    ) -> Result<(), TabStripProposalPortError> {
        if std::mem::replace(&mut self.drag_used, true) {
            return self.reject_drag(WorkspaceTabRejection::OperationNotOffered);
        }
        if correlation != self.session.correlation
            || origin != Some(TabStripProposalOrigin::TabBody)
        {
            return self.reject_drag(WorkspaceTabRejection::WrongCorrelation);
        }
        let Some((raw, record, occurrence, virtual_path)) = self.issued.source(target) else {
            return self.reject_drag(WorkspaceTabRejection::OperationNotOffered);
        };
        self.admit_start(raw, record, occurrence, virtual_path)
    }

    fn admit_start(
        &mut self,
        raw: usize,
        record: uuid::Uuid,
        occurrence: usize,
        virtual_path: bool,
    ) -> Result<(), TabStripProposalPortError> {
        let owner_ref = self
            .session
            .owner
            .upgrade()
            .ok_or(TabStripProposalPortError::Rejected)?;
        let mut owner = owner_ref.try_borrow_mut().map_err(|_| {
            self.record_delivery_fault(crate::WorkspaceProjectionError::OwnerBorrow)
        })?;
        if !self.start_is_current(&owner, raw, record)? {
            return self.reject_drag(WorkspaceTabRejection::OldProjection);
        }
        let checkpoint = self.capture_start(&owner, raw, occurrence)?;
        self.complete_start(&mut owner, checkpoint, raw, virtual_path)
    }

    fn complete_start(
        &mut self,
        owner: &mut crate::WorkspaceAppOwner,
        checkpoint: crate::WorkspaceTabDragCheckpoint,
        raw: usize,
        virtual_path: bool,
    ) -> Result<(), TabStripProposalPortError> {
        let mut admission = TabDragAdmission::new(checkpoint.clone());
        let cut = admission.cut();
        admission
            .start(cut, &checkpoint)
            .map_err(|_| TabStripProposalPortError::Rejected)?;
        self.admission = Some(admission);
        self.checkpoint = Some(checkpoint);
        self.source = Some((raw, virtual_path));
        owner.last_accepted_tab_drag_cut = Some(cut);
        self.session
            .outcomes
            .record(WorkspaceTabOutcome::DragStarted);
        Ok(())
    }

    fn start_is_current(
        &self,
        owner: &crate::WorkspaceAppOwner,
        raw: usize,
        record: uuid::Uuid,
    ) -> Result<bool, TabStripProposalPortError> {
        self.validate(owner, false)
            .map_err(|error| self.record_validation_failure(error))?;
        Ok(owner.inline_rename_request_generation == self.request
            && owner.tab_model_generation() == self.issued.generation
            && owner
                .coordinator
                .registry_for_owner()
                .owner_tab_record(raw)
                .is_some_and(|(id, _, _)| id == record))
    }

    fn capture_start(
        &self,
        owner: &crate::WorkspaceAppOwner,
        raw: usize,
        occurrence: usize,
    ) -> Result<crate::WorkspaceTabDragCheckpoint, TabStripProposalPortError> {
        match owner.capture_tab_drag_checkpoint(self.session.root, raw, occurrence) {
            Ok(Some(value)) => Ok(value),
            Ok(None) => {
                self.session.outcomes.record(WorkspaceTabOutcome::Rejected(
                    WorkspaceTabRejection::UnknownTarget,
                ));
                Err(TabStripProposalPortError::Rejected)
            }
            Err(error) => {
                self.session
                    .outcomes
                    .record(WorkspaceTabOutcome::Fault(error));
                Err(TabStripProposalPortError::Rejected)
            }
        }
    }

    fn cancel_drag(&mut self) -> Result<(), TabStripProposalPortError> {
        let Some(admission) = self.admission.as_mut() else {
            return self.reject_drag(WorkspaceTabRejection::OperationNotOffered);
        };
        admission
            .cancel(admission.cut())
            .map_err(|_| TabStripProposalPortError::Rejected)?;
        self.session
            .outcomes
            .record(WorkspaceTabOutcome::DragCancelled);
        Ok(())
    }

    fn reject_drag(&self, reason: WorkspaceTabRejection) -> Result<(), TabStripProposalPortError> {
        self.session
            .outcomes
            .record(WorkspaceTabOutcome::Rejected(reason));
        Err(TabStripProposalPortError::Rejected)
    }

    fn revoke_drag(&mut self) -> Result<(), TabStripProposalPortError> {
        let admission = self
            .admission
            .as_mut()
            .ok_or(TabStripProposalPortError::Rejected)?;
        match admission.finish(admission.cut(), None) {
            Ok(TabDragTerminal::Revoked) => {
                self.session
                    .outcomes
                    .record(WorkspaceTabOutcome::DragRevoked);
                Ok(())
            }
            _ => self.reject_drag(WorkspaceTabRejection::OperationNotOffered),
        }
    }
}
