#![cfg(test)]

use super::super::TestResult;
use crate::{
    AppGroupStore, BootstrapClipboard, BootstrapEvent, BootstrapParse, BootstrapSource,
    CallerOwnedDocuments, TextAccessPolicy, WorkspaceBootstrap, WorkspaceBootstrapInput,
    WorkspaceSaveInput,
};
use std::path::Path;

pub(super) fn restore_from_saved_session(root: &Path) -> TestResult<WorkspaceBootstrap> {
    let restarted = WorkspaceBootstrap::restore(saved_session_input(root)?)?;
    assert!(
        restarted
            .report
            .events
            .iter()
            .any(|event| matches!(event, BootstrapEvent::Source(BootstrapSource::State)))
    );
    assert!(
        restarted
            .report
            .events
            .iter()
            .any(|event| matches!(event, BootstrapEvent::Parse(BootstrapParse::V2)))
    );
    Ok(restarted)
}

fn saved_session_input(root: &Path) -> TestResult<WorkspaceBootstrapInput> {
    let settings_path = root.join("settings.json");
    let global_path = root.join("global.json");
    let mut settings: serde_json::Value = serde_json::from_slice(&std::fs::read(&settings_path)?)?;
    settings["workspace"]["restore_session"] = serde_json::Value::Bool(true);
    settings["workspace"]["open_workspace_in_tabs"] = serde_json::Value::Bool(true);
    settings["workspace"]["last_workspace"] = serde_json::to_value(root)?;
    let global = serde_json::from_slice(&std::fs::read(&global_path)?)?;
    Ok(WorkspaceBootstrapInput {
        documents: CallerOwnedDocuments::try_from_complete_documents(settings, global)?,
        store: AppGroupStore::new(settings_path, global_path),
        workspace: WorkspaceSaveInput {
            root: Some(root.to_owned()),
            ..Default::default()
        },
        policy: TextAccessPolicy { read_only: false },
        persistent_snapshot: Vec::new(),
        clipboard: BootstrapClipboard::Disabled,
    })
}
