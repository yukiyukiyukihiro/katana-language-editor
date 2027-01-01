use super::{
    WorkspaceAppOwner, WorkspaceBindingStamp, WorkspaceOperation, WorkspaceProjectionError,
};
use crate::{DocumentSelectionReport, SelectionIntent, WorkspaceOwnerFault};
use std::path::Path;

impl WorkspaceAppOwner {
    pub fn select_document_and_jump(
        &mut self,
        path: &Path,
        line: usize,
    ) -> Result<WorkspaceOperation<DocumentSelectionReport>, WorkspaceOwnerFault> {
        let operation = self.run(|owner| owner.markdown_jump_model(path, line))?;
        self.bind_markdown_jump(operation.binding_epoch.is_ok())?;
        Ok(operation)
    }

    pub(super) fn markdown_jump_model(
        &mut self,
        path: &Path,
        line: usize,
    ) -> DocumentSelectionReport {
        let report = self.coordinator.select_document(
            path,
            SelectionIntent::Foreground,
            self.context.selection(),
        );
        self.coordinator.finish_markdown_jump(line);
        report
    }

    pub(super) fn bind_markdown_jump(
        &mut self,
        valid_epoch: bool,
    ) -> Result<(), WorkspaceOwnerFault> {
        self.markdown_jump_binding = if valid_epoch {
            Some(self.binding_stamp()?)
        } else {
            None
        };
        Ok(())
    }

    pub(super) fn stage_markdown_jump(
        &mut self,
        stamp: &WorkspaceBindingStamp,
        projection_revision: u64,
    ) -> Result<(), WorkspaceProjectionError> {
        let Some(binding) = &self.markdown_jump_binding else {
            return Ok(());
        };
        if binding.same_navigation_binding(stamp)
            && let Some(line) = self.coordinator.scroll_to_line()
            && let Some(host) = self.coordinator.active_host()
        {
            let shared = host.shared();
            let mut state = shared
                .try_borrow_mut()
                .map_err(|_| WorkspaceProjectionError::HostBorrow)?;
            let edit_revision = state.snapshot().revision();
            state
                .search_navigation
                .activate_line_jump(line, edit_revision, projection_revision)?;
        }
        self.markdown_jump_binding = None;
        Ok(())
    }
}
