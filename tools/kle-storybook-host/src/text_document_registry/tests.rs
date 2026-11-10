use super::{Activation, TextDocumentRegistry};
use crate::{FunctionalEditorHost, HostError};
use katana_language_editor::editing::{ByteSelection, EditTransaction};
use std::{error::Error, fs, io, path::Path, rc::Rc};

#[path = "bulk_close/tests.rs"]
mod bulk_close;
#[path = "checkpoint.rs"]
mod checkpoint;
#[path = "cleanup.rs"]
mod cleanup;
#[path = "close.rs"]
mod close;
#[path = "disk.rs"]
mod disk;
#[path = "failures.rs"]
mod failures;
#[path = "fixture.rs"]
mod fixture;
#[path = "groups/tests.rs"]
mod groups;
#[path = "identity.rs"]
mod identity;
#[cfg(unix)]
#[path = "identity_unix.rs"]
mod identity_unix;
#[path = "lifecycle.rs"]
mod lifecycle;
#[path = "metadata/mod.rs"]
mod metadata;
#[path = "restore/tests.rs"]
mod restore;

#[path = "unloaded/mod.rs"]
mod unloaded;

pub(super) type TestResult<T = ()> = Result<T, Box<dyn Error>>;

pub(super) fn with_fs<T>(operation: impl FnOnce(&Path) -> TestResult<T>) -> TestResult<T> {
    with_directory(tempfile::tempdir()?, operation)
}

fn with_directory<T>(
    directory: tempfile::TempDir,
    operation: impl FnOnce(&Path) -> TestResult<T>,
) -> TestResult<T> {
    let result = operation(directory.path());
    match (result, directory.close()) {
        (result, Ok(())) => result,
        (Ok(_), Err(error)) => Err(error.into()),
        (Err(operation), Err(close)) => {
            Err(format!("operation failed: {operation}; tempdir close failed: {close}").into())
        }
    }
}

pub(super) fn edit(
    host: &FunctionalEditorHost,
    text: &str,
    selection: ByteSelection,
) -> Result<(), HostError> {
    let state = host.shared();
    let mut state = state.borrow_mut();
    let transaction = EditTransaction::new(state.snapshot(), text, selection)?;
    state.apply_transaction(transaction)
}

pub(super) fn history(host: &FunctionalEditorHost, redo: bool) -> Result<(), HostError> {
    let state = host.shared();
    let mut state = state.borrow_mut();
    if redo { state.redo() } else { state.undo() }
}

fn active(registry: &TextDocumentRegistry) -> TestResult<&FunctionalEditorHost> {
    registry.active_host().ok_or_else(|| "active host".into())
}

fn same_host(left: &FunctionalEditorHost, right: &FunctionalEditorHost) -> bool {
    Rc::ptr_eq(&left.shared(), &right.shared())
}

fn assert_io(actual: &io::Error, expected: &io::Error) {
    assert_eq!(actual.kind(), expected.kind());
    assert_eq!(actual.raw_os_error(), expected.raw_os_error());
    assert_eq!(actual.to_string(), expected.to_string());
}

fn write(root: &Path, name: &str, bytes: &[u8]) -> io::Result<std::path::PathBuf> {
    let path = root.join(name);
    fs::write(&path, bytes)?;
    Ok(path)
}

pub(super) fn explicit_text(record: &super::Record) -> TestResult<&FunctionalEditorHost> {
    match &record.content {
        super::RecordContent::Text(host) => Ok(host),
        super::RecordContent::Unloaded => Err("loaded fixture contains an Unloaded record".into()),
    }
}
