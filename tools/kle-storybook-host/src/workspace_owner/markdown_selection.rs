use super::{WorkspaceAppOwner, WorkspaceOperation};
use crate::{DocumentSelectionReport, SelectionIntent, WorkspaceOwnerFault};
use std::path::Path;

impl WorkspaceAppOwner {
    pub fn select_document_and_jump(
        &mut self,
        path: &Path,
        line: usize,
    ) -> Result<WorkspaceOperation<DocumentSelectionReport>, WorkspaceOwnerFault> {
        self.run(|owner| {
            let report = owner.coordinator.select_document(
                path,
                SelectionIntent::Foreground,
                owner.context.selection(),
            );
            owner.coordinator.finish_markdown_jump(line);
            report
        })
    }
}
