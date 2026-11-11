use kle_storybook_host::{DocumentAdmissionError, HostError, WorkspaceBootstrapError};
use kle_storybook_host::{WorkspaceOwnerFault, WorkspaceProjectionError};
use std::{
    fmt, io,
    path::{Path, PathBuf},
};

#[derive(Debug)]
pub(crate) enum WorkspaceStartupError {
    Io {
        path: PathBuf,
        source: io::Error,
    },
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
    Admission(DocumentAdmissionError),
    Bootstrap(WorkspaceBootstrapError),
    Host(HostError),
    Projection(WorkspaceProjectionError),
}

impl WorkspaceStartupError {
    pub(super) fn io(path: &Path, source: io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}

impl fmt::Display for WorkspaceStartupError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(formatter, "demo I/O at {}: {source}", path.display())
            }
            Self::Json { path, source } => {
                write!(formatter, "demo JSON at {}: {source}", path.display())
            }
            Self::Admission(error) => fmt::Display::fmt(error, formatter),
            Self::Bootstrap(error) => fmt::Display::fmt(error, formatter),
            Self::Host(error) => fmt::Display::fmt(error, formatter),
            Self::Projection(error) => fmt::Display::fmt(error, formatter),
        }
    }
}

impl std::error::Error for WorkspaceStartupError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match self {
            Self::Io { source, .. } => source,
            Self::Json { source, .. } => source,
            Self::Admission(error) => error,
            Self::Bootstrap(error) => error,
            Self::Host(error) => error,
            Self::Projection(error) => error,
        })
    }
}

#[derive(Debug)]
pub(crate) enum WorkspaceUpdateError {
    OwnerBorrow,
    Owner(WorkspaceOwnerFault),
    Projection(WorkspaceProjectionError),
}

impl fmt::Display for WorkspaceUpdateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OwnerBorrow => formatter.write_str("workspace owner is borrowed during update"),
            Self::Owner(error) => fmt::Display::fmt(error, formatter),
            Self::Projection(error) => fmt::Display::fmt(error, formatter),
        }
    }
}

impl std::error::Error for WorkspaceUpdateError {}
