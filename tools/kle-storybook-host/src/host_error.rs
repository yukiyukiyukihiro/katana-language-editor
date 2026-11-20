use katana_language_editor::{editing::EditingError, search::SearchError};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceRootFactoryError, KucUiSelectionRestoreError,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum HostError {
    #[error("stage key belongs to a different provider")]
    WrongProvider,
    #[error(transparent)]
    Editing(#[from] EditingError),
    #[error("history transition failed: {0}")]
    History(#[source] crate::HistoryTransitionError),
    #[error("history UI restoration is pending")]
    PendingHistoryRestore,
    #[error(transparent)]
    Search(#[from] SearchError),
    #[error("KUC text mutation did not include a final validated selection")]
    MissingFinalSelection,
    #[error(transparent)]
    Storage(#[from] crate::StorageError),
    #[error(transparent)]
    Format(#[from] crate::FormatPreparationError),
    #[error(transparent)]
    Clipboard(#[from] crate::ClipboardError),
    #[error(transparent)]
    ImageAsset(#[from] crate::image_asset_io::ImageAssetError),
    #[error("clipboard request selection does not match the current document selection")]
    StaleClipboardSelection,
    #[error("external writes cannot share an atomic host batch")]
    MixedExternalWrites,
    #[error("document edits and history operations cannot share an observed batch")]
    MixedEditAndHistory,
    #[error("terminal undo cannot take ownership of unobserved direct history")]
    UnobservedTerminalHistory,
    #[error("projection preparation failed: {0}")]
    Projection(String),
    #[error("KUC binding setup failed: {0}")]
    Binding(String),
    #[error("workspace binding failed: {0}")]
    WorkspaceBinding(#[from] crate::WorkspaceOwnerFault),
    #[error("stale host revision: expected {expected}, got {actual}")]
    StaleRevision { expected: u64, actual: u64 },
    #[error("KUC rejected a stale projection lease")]
    StaleProjection,
    #[error("KUC rejected a duplicate projection lease")]
    DuplicateProjection,
    #[error("KUC has no retained projection")]
    MissingProjection,
    #[error("search results are unavailable for the current document")]
    MissingSearchResults,
    #[error("there is no active search match")]
    NoActiveSearchMatch,
    #[error("unsupported KUC event for this host")]
    UnsupportedEvent,
    #[error("document revision overflow")]
    RevisionOverflow,
    #[error("host document state is already borrowed")]
    StateBorrowConflict,
    #[error("search scroll request sequence overflow")]
    SearchNavigationOverflow,
    #[error("search navigation journal belongs to a different candidate")]
    NavigationJournalMismatch,
    #[error("search session belongs to a different prepared candidate")]
    SearchSessionMismatch,
    #[error("previous history input document was not consumed")]
    PendingHistoryInput,
    #[error("history frame observation is missing, invalid, or not committed")]
    InvalidHistoryObservation,
    #[error("history selection belongs to a different document")]
    HistoryDocumentChanged,
    #[error("document body must be restored before its history selection")]
    HistoryBodyChanged,
}

impl HostError {
    pub(crate) fn is_handled_rejection(&self) -> bool {
        matches!(
            self,
            Self::Storage(_)
                | Self::Clipboard(_)
                | Self::ImageAsset(_)
                | Self::MixedExternalWrites
                | Self::MixedEditAndHistory
        )
    }
}

#[derive(Debug, Error)]
pub enum HistoryRestoreExecutionError {
    #[error(transparent)]
    Host(HostError),
    #[error(transparent)]
    Workspace(#[from] crate::WorkspaceProjectionError),
    #[error("KUC projection synchronization failed: {0:?}")]
    Factory(EguiTextCommandSurfaceRootFactoryError),
    #[error("KUC UI selection restoration failed: {0:?}")]
    Restore(KucUiSelectionRestoreError),
    #[error("history UI restore receipt did not match its issued request")]
    ReceiptMismatch,
    #[error("history UI rollback failed after {source}: {rollback}")]
    TerminalRollback {
        source: Box<HistoryRestoreExecutionError>,
        rollback: Box<HistoryRestoreExecutionError>,
    },
}

impl From<HostError> for HistoryRestoreExecutionError {
    fn from(error: HostError) -> Self {
        Self::Host(error)
    }
}

impl From<EguiTextCommandSurfaceRootFactoryError> for HistoryRestoreExecutionError {
    fn from(error: EguiTextCommandSurfaceRootFactoryError) -> Self {
        Self::Factory(error)
    }
}

impl From<KucUiSelectionRestoreError> for HistoryRestoreExecutionError {
    fn from(error: KucUiSelectionRestoreError) -> Self {
        Self::Restore(error)
    }
}

impl From<katana_language_editor_egui::StageRestoreError> for HistoryRestoreExecutionError {
    fn from(error: katana_language_editor_egui::StageRestoreError) -> Self {
        use katana_language_editor_egui::StageRestoreError;
        match error {
            StageRestoreError::Synchronize(error) => Self::Factory(error),
            StageRestoreError::Restore(error) => Self::Restore(error),
            StageRestoreError::MissingBefore => Self::Host(HostError::InvalidHistoryObservation),
            StageRestoreError::ReceiptMismatch => Self::ReceiptMismatch,
        }
    }
}
