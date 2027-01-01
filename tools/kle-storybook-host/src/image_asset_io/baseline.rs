use super::{ImageAssetError, io};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) struct Baseline {
    destination: PathBuf,
    existing: Option<(same_file::Handle, fs::Metadata, Vec<u8>)>,
}

impl Baseline {
    pub(super) fn capture(requested: &Path) -> Result<Self, ImageAssetError> {
        let destination = resolve(requested)?;
        let existing = match fs::metadata(&destination) {
            Ok(metadata) => {
                if !metadata.is_file() || metadata.permissions().readonly() {
                    return Err(io(
                        requested,
                        std::io::Error::new(
                            std::io::ErrorKind::PermissionDenied,
                            "asset target must be a writable regular file",
                        ),
                    ));
                }
                let handle = same_file::Handle::from_path(&destination)
                    .map_err(|error| io(requested, error))?;
                let bytes = fs::read(&destination).map_err(|error| io(requested, error))?;
                Some((handle, metadata, bytes))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(io(requested, error)),
        };
        Ok(Self {
            destination,
            existing,
        })
    }

    pub(super) fn destination(&self) -> &Path {
        &self.destination
    }

    pub(super) fn reject_document(&self, document: &Path) -> Result<(), ImageAssetError> {
        if self.destination == document {
            return Err(ImageAssetError::DocumentTarget {
                path: self.destination.clone(),
            });
        }
        let handle = match same_file::Handle::from_path(document) {
            Ok(handle) => handle,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(io(document, error)),
        };
        if self
            .existing
            .as_ref()
            .is_some_and(|(target, _, _)| target == &handle)
        {
            return Err(ImageAssetError::DocumentTarget {
                path: self.destination.clone(),
            });
        }
        Ok(())
    }

    pub(super) fn preserve_permissions(&self, file: &fs::File) -> Result<(), ImageAssetError> {
        if let Some((_, metadata, _)) = &self.existing {
            file.set_permissions(metadata.permissions())
                .map_err(|error| io(&self.destination, error))?;
        }
        Ok(())
    }

    pub(super) fn validate(&self, requested: &Path) -> Result<(), ImageAssetError> {
        let changed = || ImageAssetError::ExternalChange {
            path: requested.to_owned(),
        };
        if resolve(requested)? != self.destination {
            return Err(changed());
        }
        match (&self.existing, fs::symlink_metadata(&self.destination)) {
            (None, Err(error)) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            (Some((handle, metadata, bytes)), Ok(now)) if now.is_file() => {
                let current_handle = same_file::Handle::from_path(&self.destination)
                    .map_err(|error| io(&self.destination, error))?;
                let contents =
                    fs::read(&self.destination).map_err(|error| io(&self.destination, error))?;
                if handle == &current_handle
                    && metadata.permissions() == now.permissions()
                    && *bytes == contents
                {
                    Ok(())
                } else {
                    Err(changed())
                }
            }
            (_, Err(error)) if error.kind() != std::io::ErrorKind::NotFound => {
                Err(io(&self.destination, error))
            }
            _ => Err(changed()),
        }
    }
}

fn resolve(requested: &Path) -> Result<PathBuf, ImageAssetError> {
    match fs::symlink_metadata(requested) {
        Ok(_) => fs::canonicalize(requested).map_err(|error| io(requested, error)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let parent = requested.parent().ok_or_else(|| io(requested, error))?;
            let parent = fs::canonicalize(parent).map_err(|error| io(parent, error))?;
            let name = requested.file_name().ok_or_else(|| {
                io(
                    requested,
                    std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing asset name"),
                )
            })?;
            Ok(parent.join(name))
        }
        Err(error) => Err(io(requested, error)),
    }
}
