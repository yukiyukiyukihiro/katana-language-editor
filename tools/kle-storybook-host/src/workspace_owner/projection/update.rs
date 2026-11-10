use super::{WorkspaceLeaseProvider, WorkspaceProjectionError, WorkspaceTabOutcome};

impl WorkspaceLeaseProvider {
    pub fn advance_workspace_update(&self) -> Result<bool, WorkspaceProjectionError> {
        let mut owner = self
            .owner
            .try_borrow_mut()
            .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
        let outcome = match owner.apply_pending_tab_action() {
            Ok(Some(outcome)) => outcome,
            Ok(None) => return Ok(false),
            Err(fault) => WorkspaceTabOutcome::Fault(fault),
        };
        owner.projection.tabs.record(outcome);
        Ok(true)
    }
}

#[cfg(test)]
#[path = "update_tests.rs"]
mod tests;
