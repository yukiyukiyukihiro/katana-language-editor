use crate::{
    FormatDocumentResult, FormatPreparationError, FormatPreparationKind, FormatSaveOutcome,
    FormatSettings, StorageError, storage::StorageState,
};
use katana_language_editor::editing::{ByteSelection, DocumentSnapshot, EditingError};
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum FormatDocumentError {
    #[error(transparent)]
    Preparation(#[from] FormatPreparationError),
    #[error(transparent)]
    Editing(#[from] EditingError),
}

pub struct FormatDocument {
    snapshot: DocumentSnapshot,
    saved_revision: u64,
    storage: StorageState,
}

impl FormatDocument {
    pub fn open(path: &Path, read_only: bool) -> Result<Self, StorageError> {
        let storage = StorageState::open(path)?;
        let revision = 1;
        let snapshot = DocumentSnapshot::new(
            storage.text(),
            ByteSelection::new(storage.text().len(), storage.text().len()),
            revision,
            read_only,
        )
        .map_err(|error| StorageError::Io {
            path: path.to_owned(),
            source: std::io::Error::other(error),
        })?;
        Ok(Self {
            snapshot,
            saved_revision: revision,
            storage,
        })
    }

    pub fn snapshot(&self) -> &DocumentSnapshot {
        &self.snapshot
    }

    pub fn saved_revision(&self) -> u64 {
        self.saved_revision
    }

    pub fn is_dirty(&self) -> bool {
        self.snapshot.revision() != self.saved_revision
    }

    pub fn move_selection(&mut self, selection: ByteSelection) -> Result<(), EditingError> {
        self.snapshot = DocumentSnapshot::new(
            self.snapshot.text(),
            selection,
            self.snapshot.revision(),
            self.snapshot.is_read_only(),
        )?;
        Ok(())
    }

    pub fn format_and_save(
        &mut self,
        settings: &FormatSettings,
    ) -> Result<FormatDocumentResult, FormatDocumentError> {
        let preparation = settings.prepare(&self.snapshot)?;
        let Some(candidate) = preparation.candidate_for(&self.snapshot)? else {
            return Ok(FormatDocumentResult {
                preparation,
                save: FormatSaveOutcome::NotRequested,
            });
        };
        if preparation.kind != FormatPreparationKind::Changed {
            return Ok(FormatDocumentResult {
                preparation,
                save: FormatSaveOutcome::NotRequested,
            });
        }

        self.snapshot = candidate;
        let save = match self.save_candidate() {
            Ok(()) => FormatSaveOutcome::Saved,
            Err(error) => FormatSaveOutcome::Failed(error),
        };
        Ok(FormatDocumentResult { preparation, save })
    }

    pub fn save(&mut self) -> Result<(), FormatDocumentSaveError> {
        if self.snapshot.is_read_only() {
            return Err(EditingError::ReadOnly.into());
        }
        if !self.is_dirty() {
            return Ok(());
        }
        self.save_candidate()
            .map_err(FormatDocumentSaveError::Storage)
    }

    fn save_candidate(&mut self) -> Result<(), StorageError> {
        let mut working = self.storage.clone();
        working.prepare_save(self.snapshot.text())?;
        working.flush_save()?;
        self.storage = working;
        self.saved_revision = self.snapshot.revision();
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum FormatDocumentSaveError {
    #[error(transparent)]
    Editing(#[from] EditingError),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

#[cfg(test)]
#[path = "format_document_tests.rs"]
mod tests;
