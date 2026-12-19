use super::{WorkspaceAppOwner, WorkspaceBulkClose, WorkspaceCloseOutcome, WorkspaceCloseReport};
use crate::{SelectionIntent, WorkspaceOperation, WorkspaceOwnerFault};

impl WorkspaceAppOwner {
    pub(in crate::workspace_owner) fn close_from_tab(
        &mut self,
        index: usize,
    ) -> Result<WorkspaceOperation<WorkspaceCloseReport>, WorkspaceOwnerFault> {
        self.run(|owner| {
            let mut report = owner.normal_close(index);
            owner.after_tab_close(&mut report);
            report
        })
    }

    pub(in crate::workspace_owner) fn close_bulk_from_tab(
        &mut self,
        action: WorkspaceBulkClose,
    ) -> Result<WorkspaceOperation<WorkspaceCloseReport>, WorkspaceOwnerFault> {
        self.run(|owner| {
            let mut report = owner.bulk_close_model(action);
            owner.after_tab_close(&mut report);
            report
        })
    }

    pub(in crate::workspace_owner) fn after_tab_close(
        &mut self,
        report: &mut WorkspaceCloseReport,
    ) {
        if !matches!(
            &report.outcome,
            WorkspaceCloseOutcome::Closed { path: Some(_) } | WorkspaceCloseOutcome::BulkProcessed
        ) {
            return;
        }
        let unloaded_active = self
            .coordinator
            .registry_for_owner()
            .owner_active_record()
            .and_then(|(path, host)| host.is_none().then(|| path.to_owned()));
        if let Some(path) = unloaded_active {
            let selection = self.coordinator.select_document(
                &path,
                SelectionIntent::Foreground,
                self.context.selection(),
            );
            report.reselected_active = Some(Box::new(selection));
        }
    }
}
