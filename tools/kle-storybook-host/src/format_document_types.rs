use crate::{FormatPreparation, StorageError};

#[derive(Debug)]
pub enum FormatSaveOutcome {
    NotRequested,
    Saved,
    Failed(StorageError),
}

#[derive(Debug)]
pub struct FormatDocumentResult {
    pub preparation: FormatPreparation,
    pub save: FormatSaveOutcome,
}
