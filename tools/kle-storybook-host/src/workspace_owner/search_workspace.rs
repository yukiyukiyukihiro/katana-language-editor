use super::WorkspaceAppOwner;
use crate::{WorkspaceScanOptions, WorkspaceSearchScanner, WorkspaceSearchSnapshot};
use serde::Deserialize;
use std::{io, path::PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum WorkspaceScanSetupError {
    #[error("caller-owned settings are missing the admitted workspace object")]
    MissingWorkspace,
    #[error("invalid workspace scan configuration: {0}")]
    Configuration(#[from] serde_json::Error),
    #[error("cannot read workspace directory at {path}: {source}")]
    UnreadableRoot {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

#[derive(Deserialize)]
#[serde(default)]
struct ScanConfiguration {
    ignored_directories: Vec<String>,
    max_depth: usize,
    visible_extensions: Vec<String>,
    extensionless_excludes: Vec<String>,
}

impl Default for ScanConfiguration {
    fn default() -> Self {
        let defaults = WorkspaceScanOptions::default();
        Self {
            ignored_directories: defaults.ignored_directories,
            max_depth: defaults.max_depth,
            visible_extensions: defaults.visible_extensions,
            extensionless_excludes: defaults.extensionless_excludes,
        }
    }
}

impl ScanConfiguration {
    fn options(self) -> WorkspaceScanOptions {
        WorkspaceScanOptions {
            ignored_directories: self.ignored_directories,
            max_depth: self.max_depth,
            visible_extensions: self.visible_extensions,
            extensionless_excludes: self.extensionless_excludes,
            ..WorkspaceScanOptions::default()
        }
    }
}

impl WorkspaceAppOwner {
    pub fn scan_search_workspace(
        &self,
    ) -> Result<Option<WorkspaceSearchSnapshot>, WorkspaceScanSetupError> {
        let Some(root) = &self.context.workspace.root else {
            return Ok(None);
        };
        let settings = self.context.documents.settings();
        let value = settings
            .get("workspace")
            .cloned()
            .ok_or(WorkspaceScanSetupError::MissingWorkspace)?;
        let configuration: ScanConfiguration = serde_json::from_value(value)?;
        WorkspaceSearchScanner::scan(root, &configuration.options())
            .map(Some)
            .map_err(|source| WorkspaceScanSetupError::UnreadableRoot {
                path: root.clone(),
                source,
            })
    }
}

#[cfg(test)]
mod tests;
