use crate::{FunctionalEditorHost, HostError};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use thiserror::Error;
use uuid::Uuid;

#[path = "text_document_registry/text_host_factory.rs"]
mod text_host_factory;
use text_host_factory::TextHostFactory;

#[path = "text_document_registry/bootstrap.rs"]
mod bootstrap;
#[path = "text_document_registry/bulk_close.rs"]
mod bulk_close;
#[path = "text_document_registry/content.rs"]
mod content;
#[path = "text_document_registry/direct_restore.rs"]
mod direct_restore;
#[path = "text_document_registry/direct_selection.rs"]
pub(crate) mod direct_selection;
#[path = "text_document_registry/groups/mod.rs"]
mod groups;
#[path = "text_document_registry/owner_view.rs"]
mod owner_view;
#[path = "text_document_registry/persistent_snapshot.rs"]
mod persistent_snapshot;
#[path = "text_document_registry/pin.rs"]
mod pin;
#[path = "text_document_registry/recently_closed.rs"]
mod recently_closed;
#[path = "text_document_registry/restore.rs"]
mod restore;

pub(crate) use persistent_snapshot::{PersistentDocument, RegistryPersistentSnapshot};

#[cfg(test)]
#[path = "text_document_registry/reorder_glue_fixture.rs"]
pub(crate) mod reorder_glue_fixture;

#[cfg(test)]
#[path = "text_document_registry/registered_test_hosts.rs"]
pub(crate) mod registered_test_hosts;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activation {
    Opened,
    Reused,
    Missing,
}

#[derive(Debug, Error)]
#[error("failed to restore text document {attempted_path:?}: {source}")]
pub struct TextRestoreError {
    pub attempted_path: PathBuf,
    #[source]
    pub source: HostError,
}

pub use groups::{
    PreparedTextGroupCreation, TextReorderError, TextReorderOutcome, TextTabGroup, TextTabGroups,
};

enum RecordContent {
    Unloaded,
    Text(FunctionalEditorHost),
}

struct Record {
    identity: Uuid,
    raw_path: PathBuf,
    content: RecordContent,
    is_pinned: bool,
}

impl Record {
    fn new(raw_path: PathBuf, mut content: RecordContent, is_pinned: bool) -> Self {
        let identity = Uuid::new_v4();
        if let RecordContent::Text(host) = &mut content {
            host.document_identity = identity;
        }
        Self {
            identity,
            raw_path,
            content,
            is_pinned,
        }
    }

    fn set_content(&mut self, mut content: RecordContent) {
        if let RecordContent::Text(host) = &mut content {
            host.document_identity = self.identity;
        }
        self.content = content;
    }
}

#[derive(Default)]
pub struct TextDocumentRegistry {
    records: Vec<Record>,
    active: Option<usize>,
    recently_closed: VecDeque<(PathBuf, bool)>,
    host_factory: TextHostFactory,
}

impl TextDocumentRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn new_with_system_clipboard() -> Self {
        Self {
            host_factory: TextHostFactory::System,
            ..Self::default()
        }
    }

    pub fn active_path(&self) -> Option<&Path> {
        self.active
            .and_then(|index| self.records.get(index))
            .map(|record| record.raw_path.as_path())
    }

    pub fn active_host(&self) -> Option<&FunctionalEditorHost> {
        self.active
            .and_then(|index| self.records.get(index))
            .and_then(|record| match &record.content {
                RecordContent::Unloaded => None,
                RecordContent::Text(host) => Some(host),
            })
    }

    pub fn open_count(&self) -> usize {
        self.records.len()
    }

    pub fn paths(&self) -> impl Iterator<Item = &Path> {
        self.records.iter().map(|record| record.raw_path.as_path())
    }

    pub fn activate_text(&mut self, path: &Path, read_only: bool) -> Result<Activation, HostError> {
        if let Some(index) = self
            .records
            .iter()
            .position(|record| record.raw_path == path)
        {
            self.records[index].materialize(read_only, self.host_factory)?;
            self.active = Some(index);
            return Ok(Activation::Reused);
        }
        let host = self.host_factory.load(path, read_only)?;
        let index = self.append_unloaded(path);
        self.records[index].set_content(RecordContent::Text(host));
        self.active = Some(index);
        Ok(Activation::Opened)
    }

    pub fn activate_filename(
        &mut self,
        path: &Path,
        read_only: bool,
    ) -> Result<Activation, HostError> {
        if !path.exists() {
            return Ok(Activation::Missing);
        }
        self.activate_text(path, read_only)
    }

    pub fn force_close(&mut self, index: usize) -> Option<PathBuf> {
        if index >= self.records.len() {
            return None;
        }

        let old_active = self.active.unwrap_or(0);
        let closed = self.records.remove(index);
        self.active = if self.records.is_empty() {
            None
        } else {
            let adjusted = if old_active == index {
                /* WHY: 固定実装に合わせ、activeの前のtabを閉じても通常のindex補正はしない。 */
                old_active.saturating_sub(1)
            } else {
                old_active
            };
            Some(adjusted.min(self.records.len() - 1))
        };
        self.push_recently_closed(closed.raw_path.clone(), closed.is_pinned);
        Some(closed.raw_path)
    }
}

#[cfg(test)]
#[path = "text_document_registry/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "text_document_registry/text_host_factory_tests.rs"]
mod text_host_factory_tests;
