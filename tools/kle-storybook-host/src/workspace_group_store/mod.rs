pub(crate) mod bootstrap;
mod documents;
mod filesystem;
mod key;
mod persistence;
mod projection;
mod report;
mod validation;
mod wire;

pub use documents::{CallerOwnedDocuments, DocumentAdmissionError};
pub use report::{SaveAttempt, SaveFailure, SaveOutcome, SaveSkip, SaveStage, WorkspaceSaveReport};

use crate::text_document_registry::RegistryPersistentSnapshot;
use crate::{TextDocumentRegistry, TextTabGroups};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub struct WorkspaceSaveInput {
    pub root: Option<PathBuf>,
    pub temporary: bool,
    pub expanded_directories: HashSet<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct AppGroupStore {
    settings_path: PathBuf,
    global_path: PathBuf,
}

impl AppGroupStore {
    pub fn new(settings_path: PathBuf, global_path: PathBuf) -> Self {
        Self {
            settings_path,
            global_path,
        }
    }

    pub fn save(
        &self,
        registry: &TextDocumentRegistry,
        groups: &TextTabGroups,
        documents: &mut CallerOwnedDocuments,
        workspace: &WorkspaceSaveInput,
        settings_save_error: &mut Option<String>,
    ) -> Result<WorkspaceSaveReport, DocumentAdmissionError> {
        self.save_snapshot(
            &registry.persistent_snapshot(),
            groups,
            documents,
            workspace,
            settings_save_error,
        )
    }

    pub(crate) fn save_settings_only(
        &self,
        documents: &CallerOwnedDocuments,
        settings_save_error: &mut Option<String>,
    ) -> WorkspaceSaveReport {
        let mut report = WorkspaceSaveReport::default();
        self.save_settings(documents, settings_save_error, &mut report);
        report
    }

    fn save_snapshot(
        &self,
        snapshot: &RegistryPersistentSnapshot,
        groups: &TextTabGroups,
        documents: &mut CallerOwnedDocuments,
        workspace: &WorkspaceSaveInput,
        settings_save_error: &mut Option<String>,
    ) -> Result<WorkspaceSaveReport, DocumentAdmissionError> {
        documents.update_tabs(snapshot)?;
        let mut report = WorkspaceSaveReport::default();
        self.save_settings(documents, settings_save_error, &mut report);
        if let Some(root) = workspace_root(workspace, &mut report) {
            self.save_global(documents, root, &mut report);
            self.save_session(snapshot, groups, workspace, root, &mut report);
        }
        Ok(report)
    }

    pub(crate) fn markdown_config_path(&self) -> PathBuf {
        self.global_path.with_file_name(".markdownlint.json")
    }

    pub fn workspace_state_path(&self, root: &Path) -> std::io::Result<PathBuf> {
        let parent = self.settings_path.parent().ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "No parent dir")
        })?;
        Ok(parent
            .join("workspaces")
            .join(format!("{}.json", key::workspace_key(root))))
    }
}

fn workspace_root<'a>(
    workspace: &'a WorkspaceSaveInput,
    report: &mut WorkspaceSaveReport,
) -> Option<&'a Path> {
    let Some(root) = workspace.root.as_deref() else {
        report.skip(SaveStage::WorkspaceDecision, SaveSkip::NoWorkspace);
        return None;
    };
    if workspace.temporary {
        report.skip(SaveStage::WorkspaceDecision, SaveSkip::TemporaryWorkspace);
        return None;
    }
    report.success(SaveStage::WorkspaceDecision);
    Some(root)
}

#[cfg(test)]
mod tests;
