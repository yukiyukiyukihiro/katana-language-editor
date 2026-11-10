use super::{RecordContent, TextDocumentRegistry};
use crate::FunctionalEditorHost;
use crate::workspace_owner::WorkspaceDocumentView;
use std::path::Path;

impl TextDocumentRegistry {
    pub(crate) fn owner_raw_active(&self) -> (Option<usize>, usize) {
        (self.active, self.records.len())
    }

    pub(crate) fn owner_active_record(&self) -> Option<(&Path, Option<&FunctionalEditorHost>)> {
        let record = self.records.get(self.active?)?;
        let host = match &record.content {
            RecordContent::Text(host) => Some(host),
            RecordContent::Unloaded => None,
        };
        Some((&record.raw_path, host))
    }

    pub(crate) fn owner_active_identity(&self) -> Option<uuid::Uuid> {
        Some(self.records.get(self.active?)?.identity)
    }

    pub(crate) fn owner_tab_record(&self, index: usize) -> Option<(uuid::Uuid, &Path, bool)> {
        let record = self.records.get(index)?;
        Some((record.identity, record.raw_path.as_path(), record.is_pinned))
    }

    pub(crate) fn owner_tab_dirty(&self, index: usize) -> Result<Option<bool>, crate::HostError> {
        let Some(record) = self.records.get(index) else {
            return Ok(None);
        };
        match &record.content {
            RecordContent::Unloaded => Ok(Some(false)),
            RecordContent::Text(host) => {
                let shared = host.shared();
                let state = shared
                    .try_borrow()
                    .map_err(|_| crate::HostError::StateBorrowConflict)?;
                Ok(Some(state.is_dirty()))
            }
        }
    }

    pub(crate) fn owner_documents(&self) -> Vec<WorkspaceDocumentView> {
        self.records
            .iter()
            .map(|record| WorkspaceDocumentView {
                path: record.raw_path.clone(),
                pinned: record.is_pinned,
                loaded: matches!(&record.content, RecordContent::Text(_)),
            })
            .collect()
    }

    pub(crate) fn owner_document(&self, index: usize) -> Option<(bool, bool)> {
        let record = self.records.get(index)?;
        let dirty = match &record.content {
            RecordContent::Text(host) => host.state().dirty,
            RecordContent::Unloaded => false,
        };
        Some((record.is_pinned, dirty))
    }
}
