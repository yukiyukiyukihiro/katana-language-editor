use super::support::TestResult;
use crate::{Activation, HostError, StorageError, WorkspaceOpenError};
use std::{io, path::Path};

pub(super) fn assert_io_error(
    result: Result<Activation, WorkspaceOpenError>,
    raw_path: &Path,
    canonical_path: &Path,
    expected: &io::Error,
) -> TestResult {
    let Err(WorkspaceOpenError::Host {
        attempted_path,
        source,
    }) = result
    else {
        return Err("expected typed host error".into());
    };
    let HostError::Storage(StorageError::Io { path, source }) = source else {
        return Err("expected typed storage I/O error".into());
    };
    assert_eq!(attempted_path, raw_path);
    assert_eq!(path, canonical_path);
    assert_eq!(source.kind(), expected.kind());
    assert_eq!(source.raw_os_error(), expected.raw_os_error());
    assert_eq!(source.to_string(), expected.to_string());
    Ok(())
}
