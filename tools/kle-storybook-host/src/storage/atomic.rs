use super::StorageError;
use std::{fs, io::Write, path::Path};

pub(super) fn write(path: &Path, contents: &[u8]) -> Result<(), StorageError> {
    let parent = parent_directory(path)?;
    let mut temporary = create_temporary(path, parent)?;
    write_contents(&mut temporary, path, contents)?;
    preserve_permissions(&temporary, path)?;
    sync_temporary(&temporary, path)?;
    persist_temporary(temporary, path)
}

fn parent_directory(path: &Path) -> Result<&Path, StorageError> {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .ok_or_else(|| StorageError::Io {
            path: path.to_owned(),
            source: std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "missing parent directory",
            ),
        })
}

fn create_temporary(path: &Path, parent: &Path) -> Result<tempfile::NamedTempFile, StorageError> {
    tempfile::NamedTempFile::new_in(parent).map_err(|source| StorageError::Io {
        path: path.to_owned(),
        source,
    })
}

fn write_contents(
    temporary: &mut tempfile::NamedTempFile,
    path: &Path,
    contents: &[u8],
) -> Result<(), StorageError> {
    temporary
        .write_all(contents)
        .map_err(|source| StorageError::Io {
            path: path.to_owned(),
            source,
        })
}

fn preserve_permissions(
    temporary: &tempfile::NamedTempFile,
    path: &Path,
) -> Result<(), StorageError> {
    let permissions = fs::metadata(path)
        .map_err(|source| StorageError::Io {
            path: path.to_owned(),
            source,
        })?
        .permissions();
    if permissions.readonly() {
        return Err(StorageError::Io {
            path: path.to_owned(),
            source: std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "cannot replace a read-only file",
            ),
        });
    }
    temporary
        .as_file()
        .set_permissions(permissions)
        .map_err(|source| StorageError::Io {
            path: path.to_owned(),
            source,
        })
}

fn sync_temporary(temporary: &tempfile::NamedTempFile, path: &Path) -> Result<(), StorageError> {
    temporary
        .as_file()
        .sync_all()
        .map_err(|source| StorageError::Io {
            path: path.to_owned(),
            source,
        })
}

fn persist_temporary(temporary: tempfile::NamedTempFile, path: &Path) -> Result<(), StorageError> {
    temporary.persist(path).map_err(|error| StorageError::Io {
        path: path.to_owned(),
        source: error.error,
    })?;
    Ok(())
}
