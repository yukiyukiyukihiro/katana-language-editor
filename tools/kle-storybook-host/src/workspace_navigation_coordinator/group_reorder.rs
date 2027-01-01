use super::{GroupLifecycleSave, WorkspaceNavigationCoordinator};
use crate::TextReorderError;
#[path = "group_reorder/types.rs"]
mod types;
pub use types::{DocumentReorderDiagnostic, DocumentReorderReport};

impl WorkspaceNavigationCoordinator {
    pub fn apply_document_reorder(
        &mut self,
        from: usize,
        to: usize,
        new_group_id: Option<Option<String>>,
        save: GroupLifecycleSave<'_>,
    ) -> Result<DocumentReorderReport, TextReorderError> {
        let model_outcome = self.owner_registry_step(|registry| {
            save.groups
                .reorder_document(registry, from, to, new_group_id)
        })?;
        tracing::debug!(
            metric = "diagram_cache_skipped_by_tab_switch",
            "diagram svg cache"
        );
        let diagnostic = DocumentReorderDiagnostic::TabMoveChecksumSkipDeclared;
        save.groups.cleanup_empty_groups(&self.registry);
        let persistence = save.store.save(
            &self.registry,
            &*save.groups,
            save.documents,
            save.workspace,
            save.settings_save_error,
        );
        Ok(DocumentReorderReport {
            model_outcome,
            diagnostic,
            persistence,
        })
    }
}

#[cfg(test)]
#[path = "group_reorder/tests.rs"]
mod tests;
