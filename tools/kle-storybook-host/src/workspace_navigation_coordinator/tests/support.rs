pub(super) use super::{io_error::assert_io_error, registry_snapshot::RegistrySnapshot};
use crate::{FunctionalEditorHost, HostError, WorkspaceContentHit, WorkspaceNavigationCoordinator};
use katana_language_editor::editing::{ByteSelection, EditTransaction};
use std::{error::Error, fs, io, path::Path};

pub(super) type TestResult<T = ()> = Result<T, Box<dyn Error>>;

pub(super) fn with_fs<T>(operation: impl FnOnce(&Path) -> TestResult<T>) -> TestResult<T> {
    let directory = tempfile::tempdir()?;
    let result = operation(directory.path());
    match (result, directory.close()) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(error), Ok(())) => Err(error),
        (Ok(_), Err(error)) => Err(error.into()),
        (Err(operation), Err(close)) => {
            Err(format!("operation failed: {operation}; tempdir close failed: {close}").into())
        }
    }
}

pub(super) fn write(root: &Path, name: &str, bytes: &[u8]) -> io::Result<std::path::PathBuf> {
    let path = root.join(name);
    fs::write(&path, bytes)?;
    Ok(path)
}

pub(super) fn hit(
    path: &Path,
    line_index: usize,
    byte_range: std::ops::Range<usize>,
) -> WorkspaceContentHit {
    WorkspaceContentHit {
        path: path.to_path_buf(),
        line_index,
        byte_range,
        snippet: "snippet".to_owned(),
    }
}

pub(super) fn edit(host: &FunctionalEditorHost, text: &str) -> Result<(), HostError> {
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    let transaction = EditTransaction::new(state.snapshot(), text, ByteSelection::new(1, 4))?;
    state.apply_transaction(transaction)
}

pub(super) fn undo(host: &FunctionalEditorHost) -> Result<(), HostError> {
    host.shared().borrow_mut().undo()
}

pub(super) fn redo(host: &FunctionalEditorHost) -> Result<(), HostError> {
    host.shared().borrow_mut().redo()
}

pub(super) struct ExistingDocuments {
    pub(super) coordinator: WorkspaceNavigationCoordinator,
    pub(super) first: std::path::PathBuf,
    pub(super) second: std::path::PathBuf,
    pub(super) first_host: FunctionalEditorHost,
    pub(super) second_host: FunctionalEditorHost,
}

impl ExistingDocuments {
    pub(super) fn assert_disk_unchanged(&self) -> TestResult {
        assert_eq!(fs::read(&self.first)?, b"alpha");
        assert_eq!(fs::read(&self.second)?, b"beta");
        Ok(())
    }
}

pub(super) fn reversed(start: usize, end: usize) -> std::ops::Range<usize> {
    std::ops::Range { start, end }
}

pub(super) fn existing_documents(root: &Path) -> TestResult<ExistingDocuments> {
    let first = write(root, "first.md", b"alpha")?;
    let second = write(root, "second.md", b"beta")?;
    let mut coordinator = WorkspaceNavigationCoordinator::new();
    coordinator.select_filename(&first, false)?;
    let first_host = coordinator.active_host().ok_or("first host")?.clone();
    edit(&first_host, "intermediate")?;
    edit(&first_host, "edited")?;
    undo(&first_host)?;
    let before = first_host.state();
    coordinator.select_filename(&second, true)?;
    assert_eq!(first_host.state(), before);
    let second_host = coordinator.active_host().ok_or("second host")?.clone();
    Ok(ExistingDocuments {
        coordinator,
        first,
        second,
        first_host,
        second_host,
    })
}
