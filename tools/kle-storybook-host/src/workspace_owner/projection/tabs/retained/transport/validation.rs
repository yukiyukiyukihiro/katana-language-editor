use super::LeasePort;
use crate::{WorkspaceProjectionError, WorkspaceTabOutcome, WorkspaceTabRejection};
use katana_ui_core::egui::text_command_surface::TabStripProposalPortError;

pub(in crate::workspace_owner::projection::tabs::retained) enum DeliveryValidationFailure {
    Rejected(WorkspaceTabRejection),
    Fault(WorkspaceProjectionError),
}

impl LeasePort {
    pub(in crate::workspace_owner::projection::tabs::retained) fn record_validation_failure(
        &self,
        failure: DeliveryValidationFailure,
    ) -> TabStripProposalPortError {
        let outcome = match failure {
            DeliveryValidationFailure::Rejected(reason) => WorkspaceTabOutcome::Rejected(reason),
            DeliveryValidationFailure::Fault(error) => WorkspaceTabOutcome::DeliveryFault(error),
        };
        self.session.outcomes.record(outcome);
        TabStripProposalPortError::Rejected
    }

    pub(in crate::workspace_owner::projection::tabs::retained) fn record_delivery_fault(
        &self,
        error: WorkspaceProjectionError,
    ) -> TabStripProposalPortError {
        self.record_validation_failure(DeliveryValidationFailure::Fault(error))
    }

    pub(super) fn with_current_port(
        &self,
        apply: impl FnOnce(&mut super::super::WorkspaceTabPort) -> Result<(), TabStripProposalPortError>,
    ) -> Result<(), TabStripProposalPortError> {
        let mut port = self
            .session
            .port
            .try_borrow_mut()
            .map_err(|_| self.record_delivery_fault(WorkspaceProjectionError::TabPortBorrow))?;
        let current = port
            .as_mut()
            .ok_or_else(|| self.record_delivery_fault(WorkspaceProjectionError::MissingTabPort))?;
        apply(current)
    }
}
