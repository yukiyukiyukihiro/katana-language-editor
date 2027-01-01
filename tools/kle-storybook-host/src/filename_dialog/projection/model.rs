use katana_ui_core::egui::text_command_surface::{
    KucDialogControls, KucDialogTarget, SelectionDialogProjectionError,
    SelectionDialogProjectionLease,
};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilenameDialogLabels {
    pub title: String,
    pub mode: String,
    pub match_case: String,
    pub match_word: String,
    pub use_regex: String,
    pub controls: KucDialogControls,
}

#[derive(Debug)]
pub struct FilenameDialogProjection {
    pub(super) lease: SelectionDialogProjectionLease,
    pub(super) selection: FilenameDialogSelection,
}

impl FilenameDialogProjection {
    pub fn into_parts(self) -> (SelectionDialogProjectionLease, FilenameDialogSelection) {
        (self.lease, self.selection)
    }
}

#[derive(Debug)]
pub struct FilenameDialogSelection {
    pub(super) revision: u64,
    pub(super) targets: Vec<(KucDialogTarget, PathBuf)>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum FilenameDialogProjectionError {
    #[error(transparent)]
    Kuc(#[from] SelectionDialogProjectionError),
    #[error("filename result row index exceeds u64")]
    RowOverflow,
    #[error("filename selection revision does not match the projection")]
    StaleRevision { expected: u64, received: u64 },
    #[error("unknown filename dialog mode")]
    UnknownMode,
    #[error("unknown filename result target")]
    UnknownTarget,
    #[error("unsupported filename selection operation")]
    UnsupportedOperation,
}
