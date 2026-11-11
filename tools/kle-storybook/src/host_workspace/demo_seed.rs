use super::WorkspaceStartupError;
use serde_json::Value;
use std::{fs, io::Write, path::Path};

pub(super) fn prepare_directory(path: &Path) -> Result<(), WorkspaceStartupError> {
    reject_symlink(path)?;
    fs::create_dir_all(path).map_err(|error| WorkspaceStartupError::io(path, error))
}

pub(super) fn reject_symlink(path: &Path) -> Result<(), WorkspaceStartupError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(WorkspaceStartupError::io(
            path,
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "demo state must not be a symlink",
            ),
        )),
        Ok(_) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(WorkspaceStartupError::io(path, error)),
    }
}

pub(super) fn read(path: &Path) -> Result<Value, WorkspaceStartupError> {
    reject_symlink(path)?;
    let bytes = fs::read(path).map_err(|error| WorkspaceStartupError::io(path, error))?;
    serde_json::from_slice(&bytes).map_err(|source| WorkspaceStartupError::Json {
        path: path.into(),
        source,
    })
}

pub(super) fn read_or_default(
    path: &Path,
    initial: Value,
) -> Result<(Value, bool), WorkspaceStartupError> {
    match read(path) {
        Ok(value) => Ok((value, false)),
        Err(WorkspaceStartupError::Io { source, .. })
            if source.kind() == std::io::ErrorKind::NotFound =>
        {
            Ok((initial, true))
        }
        Err(error) => Err(error),
    }
}

pub(super) fn read_or_create(
    path: &Path,
    initial: Value,
) -> Result<(Value, bool), WorkspaceStartupError> {
    reject_symlink(path)?;
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(|value| (value, false))
            .map_err(|source| WorkspaceStartupError::Json {
                path: path.into(),
                source,
            }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => create(path, initial),
        Err(error) => Err(WorkspaceStartupError::io(path, error)),
    }
}

fn create(path: &Path, initial: Value) -> Result<(Value, bool), WorkspaceStartupError> {
    let bytes =
        serde_json::to_vec_pretty(&initial).map_err(|source| WorkspaceStartupError::Json {
            path: path.into(),
            source,
        })?;
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
    {
        Ok(mut file) => {
            file.write_all(&bytes)
                .and_then(|()| file.sync_all())
                .map_err(|error| WorkspaceStartupError::io(path, error))?;
            Ok((initial, true))
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            read(path).map(|value| (value, false))
        }
        Err(error) => Err(WorkspaceStartupError::io(path, error)),
    }
}
