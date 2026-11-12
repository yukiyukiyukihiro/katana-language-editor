use crate::ImageAssetPlan;
use std::path::{Path, PathBuf};
use thiserror::Error;

mod baseline;
mod filesystem;
#[cfg(test)]
mod tests;

#[derive(Debug, Error)]
pub enum ImageAssetError {
    #[error("image paste requires a saved document path")]
    UnsavedDocument,
    #[error("unsupported image file extension at {path}")]
    UnsupportedFile { path: PathBuf },
    #[error("invalid image ingest setting: {field}")]
    InvalidSettings { field: &'static str },
    #[error("image paste cannot share a batch with another image or document revision change")]
    ConflictingBatch,
    #[error("image asset destination aliases the active document: {path}")]
    DocumentTarget { path: PathBuf },
    #[error("image asset I/O failed at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("image asset path changed before publication: {path}")]
    ExternalChange { path: PathBuf },
    #[error("image asset operation failed: {original}; cleanup failed: {failures:?}")]
    Cleanup {
        #[source]
        original: Box<ImageAssetError>,
        failures: Vec<(PathBuf, std::io::Error)>,
    },
}

pub(super) fn io(path: &Path, source: std::io::Error) -> ImageAssetError {
    ImageAssetError::Io {
        path: path.to_owned(),
        source,
    }
}

pub(crate) struct ImageAssetWriter;

impl ImageAssetWriter {
    pub(crate) fn publish(
        plan: &ImageAssetPlan,
        bytes: &[u8],
        document: &Path,
    ) -> Result<(), ImageAssetError> {
        let mut directories = Vec::new();
        let mut temporary: Option<tempfile::NamedTempFile> = None;
        let result = publish_inner(plan, bytes, document, &mut directories, &mut temporary);
        match result {
            Ok(()) => Ok(()),
            Err(original) => {
                let failures = filesystem::cleanup(temporary, directories);
                if failures.is_empty() {
                    Err(original)
                } else {
                    Err(ImageAssetError::Cleanup {
                        original: Box::new(original),
                        failures,
                    })
                }
            }
        }
    }
}

fn publish_inner(
    plan: &ImageAssetPlan,
    bytes: &[u8],
    document: &Path,
    directories: &mut Vec<filesystem::OwnedDirectory>,
    temporary: &mut Option<tempfile::NamedTempFile>,
) -> Result<(), ImageAssetError> {
    let requested = plan.destination();
    let parent = requested.parent().ok_or_else(|| {
        io(
            requested,
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing asset parent"),
        )
    })?;
    filesystem::prepare_directory(parent, plan.create_directory_if_not_exists(), directories)?;
    let baseline = baseline::Baseline::capture(requested)?;
    baseline.reject_document(document)?;
    *temporary = Some(filesystem::temporary(baseline.destination())?);
    write_temporary(temporary, bytes, &baseline)?;
    baseline.validate(requested)?;
    baseline.reject_document(document)?;
    let file = temporary
        .take()
        .ok_or_else(|| io(requested, std::io::Error::other("missing asset temporary")))?;
    if let Err(error) = file.persist(baseline.destination()) {
        *temporary = Some(error.file);
        return Err(io(requested, error.error));
    }
    Ok(())
}

fn write_temporary(
    temporary: &mut Option<tempfile::NamedTempFile>,
    bytes: &[u8],
    baseline: &baseline::Baseline,
) -> Result<(), ImageAssetError> {
    use std::io::Write;
    let requested = baseline.destination();
    let file = temporary
        .as_mut()
        .ok_or_else(|| io(requested, std::io::Error::other("missing asset temporary")))?;
    let path = file.path().to_owned();
    file.write_all(bytes).map_err(|error| io(&path, error))?;
    baseline.preserve_permissions(file.as_file())?;
    file.as_file()
        .sync_all()
        .map_err(|error| io(&path, error))?;
    filesystem::verify_temporary(file)?;
    Ok(())
}
