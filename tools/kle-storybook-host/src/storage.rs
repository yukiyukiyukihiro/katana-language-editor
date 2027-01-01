use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};
use thiserror::Error;

mod atomic;
#[cfg(test)]
mod tests;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("storage I/O failed at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("document changed outside this host: {path}")]
    ExternalChange { path: PathBuf },
    #[error("storage is not connected to a file")]
    Unconfigured,
}

#[derive(Clone)]
pub(crate) struct StorageState {
    baseline: Arc<str>,
    pending: Option<Arc<str>>,
    path: Option<PathBuf>,
}

impl StorageState {
    pub(crate) fn memory(text: &str) -> Self {
        Self {
            baseline: Arc::from(text),
            pending: None,
            path: None,
        }
    }

    pub(crate) fn open(path: &Path) -> Result<Self, StorageError> {
        let path = fs::canonicalize(path).map_err(|source| StorageError::Io {
            path: path.to_owned(),
            source,
        })?;
        let text = fs::read_to_string(&path).map_err(|source| StorageError::Io {
            path: path.clone(),
            source,
        })?;
        Ok(Self {
            baseline: Arc::from(text),
            pending: None,
            path: Some(path),
        })
    }

    pub(crate) fn demo(directory: &Path, initial: &str) -> Result<Self, StorageError> {
        fs::create_dir_all(directory).map_err(|source| StorageError::Io {
            path: directory.to_owned(),
            source,
        })?;
        let path = directory.join("document.md");
        create_demo_file(directory, &path, initial)?;
        Self::open(&path)
    }

    pub(crate) fn text(&self) -> &str {
        &self.baseline
    }
    pub(crate) fn can_save(&self) -> bool {
        self.path.is_some()
    }
    pub(crate) fn document_path(&self) -> Option<&Path> {
        self.path
            .as_deref()
            .filter(|path| !path.as_os_str().is_empty())
    }
    pub(crate) fn has_pending_save(&self) -> bool {
        self.pending.is_some()
    }
    pub(crate) fn is_markdown_file(&self) -> bool {
        self.path
            .as_deref()
            .and_then(Path::extension)
            .and_then(std::ffi::OsStr::to_str)
            .is_some_and(|extension| {
                extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("markdown")
            })
    }
    pub(crate) fn prepare_save(&mut self, text: &str) -> Result<(), StorageError> {
        if self.path.is_none() {
            return Err(StorageError::Unconfigured);
        }
        self.pending = Some(Arc::from(text));
        Ok(())
    }

    pub(crate) fn flush_save(&mut self) -> Result<(), StorageError> {
        let Some(pending) = self.pending.clone() else {
            return Ok(());
        };
        let path = self.path.as_ref().ok_or(StorageError::Unconfigured)?;
        let disk = fs::read_to_string(path).map_err(|source| StorageError::Io {
            path: path.clone(),
            source,
        })?;
        if disk != self.baseline.as_ref() {
            return Err(StorageError::ExternalChange { path: path.clone() });
        }
        atomic::write(path, pending.as_bytes())?;
        self.baseline = pending;
        self.pending = None;
        Ok(())
    }
}

fn create_demo_file(directory: &Path, path: &Path, initial: &str) -> Result<(), StorageError> {
    let mut temporary =
        tempfile::NamedTempFile::new_in(directory).map_err(|source| StorageError::Io {
            path: directory.to_owned(),
            source,
        })?;
    write_demo_contents(&mut temporary, path, initial)?;
    match temporary.persist_noclobber(path) {
        Ok(_) => Ok(()),
        Err(error) if error.error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(StorageError::Io {
            path: path.to_owned(),
            source: error.error,
        }),
    }
}

fn write_demo_contents(
    temporary: &mut tempfile::NamedTempFile,
    path: &Path,
    initial: &str,
) -> Result<(), StorageError> {
    use std::io::Write;
    temporary
        .write_all(initial.as_bytes())
        .map_err(|source| StorageError::Io {
            path: path.to_owned(),
            source,
        })?;
    temporary
        .as_file()
        .sync_all()
        .map_err(|source| StorageError::Io {
            path: path.to_owned(),
            source,
        })
}
