use crate::{HostError, host::State, search_events::SearchEventHandler};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceGlobalOperation {
    Save,
    ToggleDocSearch,
}

#[derive(Clone, Copy)]
pub(crate) struct GlobalOperationRequest {
    pub(crate) operation: WorkspaceGlobalOperation,
    virtual_document: bool,
}

impl GlobalOperationRequest {
    pub(crate) fn for_document(operation: WorkspaceGlobalOperation, path: &Path) -> Option<Self> {
        let path = path.to_string_lossy();
        if operation == WorkspaceGlobalOperation::ToggleDocSearch
            && ["Katana://Welcome", "Katana://Guide", "Katana://ChangeLog"]
                .into_iter()
                .any(|prefix| path.starts_with(prefix))
        {
            return None;
        }
        Some(Self {
            operation,
            virtual_document: path.starts_with("Katana://"),
        })
    }

    pub(crate) fn apply(self, state: &mut State) -> Result<(), HostError> {
        match self.operation {
            WorkspaceGlobalOperation::ToggleDocSearch => SearchEventHandler::toggle(state),
            WorkspaceGlobalOperation::Save => self.save(state),
        }
    }

    fn save(self, state: &mut State) -> Result<(), HostError> {
        if !state.is_dirty() {
            return Ok(());
        }
        if state.image_ingest.has_pending() {
            return Err(HostError::MixedExternalWrites);
        }
        if self.virtual_document {
            if state.storage.can_save() {
                return Err(HostError::UnsupportedEvent);
            }
            state.saved_revision = state.snapshot.revision();
            return Ok(());
        }
        /* WHY: 原本のSaveは編集可否では除外せず、既存の保存準備とIO commitを使う。 */
        state.prepare_persisted_save()
    }
}
