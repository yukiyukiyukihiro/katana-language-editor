use super::WorkspaceAppOwner;
use crate::TextTabGroup;
use std::path::PathBuf;

mod drag_checkpoint;
pub use drag_checkpoint::WorkspaceTabDragCheckpoint;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TabMutationKey {
    records: Vec<Option<(uuid::Uuid, PathBuf, bool)>>,
    active: Option<usize>,
    groups: Vec<TextTabGroup>,
}

impl WorkspaceAppOwner {
    /// 構造値が元に戻っても再利用しない操作世代。UI状態や投影revisionではない。
    pub fn tab_model_generation(&self) -> uuid::Uuid {
        self.tab_model_generation
    }

    pub(super) fn tab_mutation_key(&self) -> TabMutationKey {
        let registry = self.coordinator.registry_for_owner();
        TabMutationKey {
            records: (0..registry.open_count())
                .map(|index| {
                    registry
                        .owner_tab_record(index)
                        .map(|(identity, path, pinned)| (identity, path.to_owned(), pinned))
                })
                .collect(),
            active: registry.owner_raw_active().0,
            groups: self.context.groups.groups().to_vec(),
        }
    }

    pub(super) fn observe_tab_model_change(&mut self, before: &TabMutationKey) {
        let current = self.tab_mutation_key();
        if current.groups != before.groups {
            self.group_model_generation = uuid::Uuid::new_v4();
        }
        if current != *before {
            self.tab_model_generation = uuid::Uuid::new_v4();
        }
    }
}

#[cfg(test)]
mod tests;
