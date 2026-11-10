use super::TextDocumentRegistry;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PersistentDocument {
    pub(crate) raw_path: PathBuf,
    pub(crate) pinned: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RegistryPersistentSnapshot {
    pub(crate) documents: Vec<PersistentDocument>,
    pub(crate) raw_active_index: Option<usize>,
}

impl TextDocumentRegistry {
    pub(crate) fn persistent_snapshot(&self) -> RegistryPersistentSnapshot {
        RegistryPersistentSnapshot {
            documents: self
                .records
                .iter()
                .map(|record| PersistentDocument {
                    raw_path: record.raw_path.clone(),
                    pinned: record.is_pinned,
                })
                .collect(),
            raw_active_index: self.active,
        }
    }
}

#[cfg(test)]
#[path = "persistent_snapshot/tests.rs"]
mod tests;
