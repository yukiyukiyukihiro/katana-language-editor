use super::{TabMutationKey, WorkspaceAppOwner};
use crate::workspace_owner::{WorkspaceBindingStamp, WorkspaceOwnerFault};
use uuid::Uuid;

/// ドラッグ開始時のowner状態。rootとoccurrenceの実port対応は呼出し側が検証する。
#[derive(Clone)]
pub struct WorkspaceTabDragCheckpoint {
    model: TabMutationKey,
    model_generation: Uuid,
    binding: WorkspaceBindingStamp,
    root: Uuid,
    inline_request_generation: Uuid,
    source: usize,
    record: Uuid,
    occurrence: usize,
}

impl PartialEq for WorkspaceTabDragCheckpoint {
    fn eq(&self, other: &Self) -> bool {
        self.model == other.model
            && self.model_generation == other.model_generation
            && self.binding.same_navigation_binding(&other.binding)
            && self.root == other.root
            && self.inline_request_generation == other.inline_request_generation
            && self.source == other.source
            && self.record == other.record
            && self.occurrence == other.occurrence
    }
}

impl Eq for WorkspaceTabDragCheckpoint {}

impl WorkspaceTabDragCheckpoint {
    pub(in crate::workspace_owner) fn source_slot(&self) -> usize {
        self.source
    }

    /// occurrenceの対象対応はこの比較では検証しない。
    pub fn matches_owner(
        &self,
        owner: &WorkspaceAppOwner,
        root: Uuid,
    ) -> Result<bool, WorkspaceOwnerFault> {
        Ok(owner
            .capture_tab_drag_checkpoint(root, self.source, self.occurrence)?
            .as_ref()
            == Some(self))
    }
}

impl WorkspaceAppOwner {
    /// occurrenceはcatalogで検証済みの意味上の出現番号を受け取る。
    pub fn capture_tab_drag_checkpoint(
        &self,
        root: Uuid,
        source: usize,
        occurrence: usize,
    ) -> Result<Option<WorkspaceTabDragCheckpoint>, WorkspaceOwnerFault> {
        let binding = self.binding_stamp()?;
        let Some((record, _, _)) = self
            .coordinator
            .registry_for_owner()
            .owner_tab_record(source)
        else {
            return Ok(None);
        };
        Ok(Some(WorkspaceTabDragCheckpoint {
            model: self.tab_mutation_key(),
            model_generation: self.tab_model_generation(),
            binding,
            root,
            inline_request_generation: self.inline_rename_request_generation,
            source,
            record,
            occurrence,
        }))
    }
}

#[cfg(test)]
mod tests;
