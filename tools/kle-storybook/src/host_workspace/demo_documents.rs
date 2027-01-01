use super::{WorkspaceStartupError, demo_seed};
use kle_storybook_host::{CallerOwnedDocuments, FunctionalEditorHost};
use serde_json::json;
use std::path::Path;

pub(super) fn read_or_create(
    root: &Path,
    config: &Path,
) -> Result<CallerOwnedDocuments, WorkspaceStartupError> {
    let settings_path = config.join("settings.json");
    let global_path = config.join("global.json");
    let (settings, missing) = demo_seed::read_or_default(&settings_path, initial_settings(root))?;
    let (global, _) = demo_seed::read_or_default(&global_path, initial_global())?;
    let prepared = CallerOwnedDocuments::try_from_complete_documents(settings, global)
        .map_err(WorkspaceStartupError::Admission)?;
    if missing {
        seed_missing_document(root)?;
    }
    demo_seed::read_or_create(&settings_path, prepared.settings())?;
    demo_seed::read_or_create(&global_path, prepared.global())?;
    let settings = demo_seed::read(&settings_path)?;
    let global = demo_seed::read(&global_path)?;
    CallerOwnedDocuments::try_from_complete_documents(settings, global)
        .map_err(WorkspaceStartupError::Admission)
}

fn initial_settings(root: &Path) -> serde_json::Value {
    json!({
        "workspace": { "restore_session": true, "open_workspace_in_tabs": true,
            "last_workspace": root, "open_tabs": [root.join("document.md")], "active_tab_idx": 0 },
        "behavior": { "confirm_close_dirty_tab": true }
    })
}

fn initial_global() -> serde_json::Value {
    json!({
        "persisted": [], "histories": [], "open_workspace_tabs": [], "active_workspace": null
    })
}

fn seed_missing_document(root: &Path) -> Result<(), WorkspaceStartupError> {
    let document = root.join("document.md");
    match std::fs::symlink_metadata(&document) {
        Ok(_) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            FunctionalEditorHost::demo_workspace(root)
                .map(drop)
                .map_err(WorkspaceStartupError::Host)
        }
        Err(error) => Err(WorkspaceStartupError::io(&document, error)),
    }
}
