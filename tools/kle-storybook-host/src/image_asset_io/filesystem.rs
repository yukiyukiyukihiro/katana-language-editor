use super::{ImageAssetError, io};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) struct OwnedDirectory {
    path: PathBuf,
    handle: Option<same_file::Handle>,
}

pub(super) fn prepare_directory(
    path: &Path,
    create: bool,
    owned: &mut Vec<OwnedDirectory>,
) -> Result<(), ImageAssetError> {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_dir() => return Ok(()),
        Ok(_) => {
            return Err(io(
                path,
                std::io::Error::new(
                    std::io::ErrorKind::NotADirectory,
                    "asset parent is not a directory",
                ),
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound && create => {}
        Err(error) => return Err(io(path, error)),
    }
    if let Some(parent) = path.parent().filter(|path| !path.as_os_str().is_empty()) {
        prepare_directory(parent, create, owned)?;
    }
    create_directory(path, owned)
}

fn create_directory(path: &Path, owned: &mut Vec<OwnedDirectory>) -> Result<(), ImageAssetError> {
    match fs::create_dir(path) {
        Ok(()) => {
            owned.push(OwnedDirectory {
                path: path.to_owned(),
                handle: None,
            });
            let handle = same_file::Handle::from_path(path).map_err(|error| io(path, error))?;
            if let Some(directory) = owned.last_mut() {
                directory.handle = Some(handle);
            }
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            let metadata = fs::metadata(path).map_err(|error| io(path, error))?;
            if metadata.is_dir() {
                Ok(())
            } else {
                Err(io(path, error))
            }
        }
        Err(error) => Err(io(path, error)),
    }
}

pub(super) fn temporary(destination: &Path) -> Result<tempfile::NamedTempFile, ImageAssetError> {
    let parent = destination.parent().ok_or_else(|| {
        io(
            destination,
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing asset parent"),
        )
    })?;
    let mut file = tempfile::NamedTempFile::new_in(parent).map_err(|error| io(parent, error))?;
    /* WHY: 失敗時の回収を明示し、Dropでの削除失敗を隠さない。 */
    file.disable_cleanup(true);
    Ok(file)
}

pub(super) fn verify_temporary(file: &tempfile::NamedTempFile) -> Result<(), ImageAssetError> {
    let cloned = file
        .as_file()
        .try_clone()
        .map_err(|error| io(file.path(), error))?;
    let before = same_file::Handle::from_file(cloned).map_err(|error| io(file.path(), error))?;
    let handle =
        same_file::Handle::from_path(file.path()).map_err(|error| io(file.path(), error))?;
    let now = fs::symlink_metadata(file.path()).map_err(|error| io(file.path(), error))?;
    if now.is_file() && before == handle {
        Ok(())
    } else {
        Err(ImageAssetError::ExternalChange {
            path: file.path().to_owned(),
        })
    }
}

pub(super) fn cleanup(
    temporary: Option<tempfile::NamedTempFile>,
    directories: Vec<OwnedDirectory>,
) -> Vec<(PathBuf, std::io::Error)> {
    let mut failures = Vec::new();
    if let Some(file) = temporary
        && let Err(failure) = cleanup_temporary(file)
    {
        failures.push(failure);
    }
    for directory in directories.into_iter().rev() {
        if let Err(failure) = cleanup_directory(directory) {
            failures.push(failure);
        }
    }
    failures
}

fn cleanup_temporary(file: tempfile::NamedTempFile) -> Result<(), (PathBuf, std::io::Error)> {
    let path = file.path().to_owned();
    match verify_temporary(&file) {
        Ok(()) => file.close().map_err(|error| (path, error)),
        Err(error) => Err((path, std::io::Error::other(error))),
    }
}

fn cleanup_directory(directory: OwnedDirectory) -> Result<(), (PathBuf, std::io::Error)> {
    let result = fs::symlink_metadata(&directory.path).and_then(|now| {
        let handle = same_file::Handle::from_path(&directory.path)?;
        if now.is_dir() && directory.handle.as_ref() == Some(&handle) {
            fs::remove_dir(&directory.path)
        } else {
            Err(std::io::Error::other(
                "owned directory changed during cleanup",
            ))
        }
    });
    result.map_err(|error| (directory.path, error))
}
