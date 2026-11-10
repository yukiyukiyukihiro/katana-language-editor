use crate::{
    FunctionalEditorHost, HostError, INITIAL_DOCUMENT, host::State, storage::StorageState,
};
use katana_language_editor::editing::EditingError;
use std::path::Path;

impl FunctionalEditorHost {
    pub fn with_file(path: &Path, read_only: bool) -> Result<Self, HostError> {
        Self::from_storage(StorageState::open(path)?, read_only)
    }

    pub fn demo_workspace(directory: &Path) -> Result<Self, HostError> {
        Self::from_storage(StorageState::demo(directory, INITIAL_DOCUMENT)?, false)
    }

    fn from_storage(storage: StorageState, read_only: bool) -> Result<Self, HostError> {
        let host = Self::with_document(storage.text(), read_only)?;
        host.shared().borrow_mut().storage = storage;
        Ok(host)
    }
}

impl State {
    pub(crate) fn prepare_save(&mut self) -> Result<(), HostError> {
        if self.snapshot().is_read_only() {
            return Err(EditingError::ReadOnly.into());
        }
        if !self.storage.can_save() {
            return Err(crate::StorageError::Unconfigured.into());
        }
        self.prepare_persisted_save()
    }

    pub(crate) fn prepare_persisted_save(&mut self) -> Result<(), HostError> {
        if !self.is_dirty() {
            return Ok(());
        }
        self.storage.prepare_save(self.snapshot.text())?;
        self.pending_save_revision = Some(self.snapshot.revision());
        Ok(())
    }

    pub(crate) fn flush_save(&mut self) -> Result<(), HostError> {
        self.storage.flush_save()?;
        if let Some(revision) = self.pending_save_revision.take() {
            self.saved_revision = revision;
        }
        Ok(())
    }
}
