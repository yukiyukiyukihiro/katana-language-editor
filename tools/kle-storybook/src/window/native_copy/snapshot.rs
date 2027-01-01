use super::evidence::CopyChecks;
use super::{TEXT, TestResult, fixture::Fixture};
use katana_language_editor::editing::ByteSelection;
use kle_storybook_host::{ActiveDocumentView, DocumentState, WorkspaceDocumentView};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Snapshot {
    pub(super) document: DocumentState,
    pub(super) path: PathBuf,
    pub(super) binding_epoch: u64,
    documents: Vec<WorkspaceDocumentView>,
    raw_active: Option<usize>,
    pending: Vec<PathBuf>,
    settings_error: Option<String>,
    pub(super) filesystem: Vec<(PathBuf, Vec<u8>)>,
    pub(super) settings: serde_json::Value,
    global: serde_json::Value,
}

impl Fixture {
    pub(super) fn snapshot(&self) -> TestResult<Snapshot> {
        let snapshot = self.image_snapshot()?;
        assert_eq!(snapshot.document.text, TEXT);
        assert!(!snapshot.document.read_only && !snapshot.document.dirty);
        Ok(snapshot)
    }

    pub(super) fn image_snapshot(&self) -> TestResult<Snapshot> {
        let owner = self.owner.try_borrow()?;
        let view = owner.view();
        let ActiveDocumentView::Text { path, state } = view.active else {
            return Err("active document is not text".into());
        };
        assert!(view.pending.is_empty());
        let mut filesystem = Vec::new();
        files(
            self.directory.path(),
            self.directory.path(),
            &self.sink,
            &mut filesystem,
        )?;
        Ok(Snapshot {
            document: state,
            path,
            binding_epoch: view.binding_epoch?,
            documents: view.documents,
            raw_active: view.raw_active_index,
            pending: view.pending,
            settings_error: view.settings_save_error.map(str::to_owned),
            filesystem,
            settings: view.settings.settings(),
            global: view.settings.global(),
        })
    }
}

impl Snapshot {
    pub(super) fn assert_owner_unchanged(&self, after: &Self) {
        assert_eq!(self.path, after.path);
        assert_eq!(self.binding_epoch, after.binding_epoch);
        assert_eq!(self.documents, after.documents);
        assert_eq!(self.raw_active, after.raw_active);
        assert_eq!(self.pending, after.pending);
        assert_eq!(self.settings_error, after.settings_error);
        assert_eq!(self.settings, after.settings);
        assert_eq!(self.global, after.global);
    }
    pub(super) fn copy_checks(
        &self,
        after: &Self,
        sentinel_verified: bool,
        copy_verified: bool,
    ) -> CopyChecks {
        let checks = CopyChecks {
            sentinel_verified,
            copy_verified,
            state_unchanged: self == after,
            filesystem_unchanged: self.filesystem_unchanged(after),
        };
        assert!(checks.state_unchanged && checks.filesystem_unchanged);
        checks
    }

    pub(super) fn selected_text(&self) -> TestResult<&str> {
        Ok(self
            .document
            .text
            .get(self.document.selection.range())
            .ok_or("invalid byte selection")?)
    }

    pub(super) fn assert_selection_change(
        &self,
        mut after: Self,
        anchor: usize,
        focus: usize,
    ) -> TestResult {
        assert_eq!(after.document.selection, ByteSelection::new(anchor, focus));
        after.document.selection = self.document.selection;
        assert_eq!(&after, self);
        Ok(())
    }

    pub(super) fn filesystem_unchanged(&self, after: &Self) -> bool {
        self.filesystem == after.filesystem
    }
}

fn files(
    root: &Path,
    directory: &Path,
    sink: &Path,
    result: &mut Vec<(PathBuf, Vec<u8>)>,
) -> TestResult {
    let mut entries = fs::read_dir(directory)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let path = entry.path();
        let info = fs::symlink_metadata(&path)?;
        assert!(!info.file_type().is_symlink());
        if info.is_dir() {
            files(root, &path, sink, result)?;
        } else if path != sink {
            assert!(info.is_file());
            result.push((path.strip_prefix(root)?.to_owned(), fs::read(path)?));
        }
    }
    Ok(())
}
