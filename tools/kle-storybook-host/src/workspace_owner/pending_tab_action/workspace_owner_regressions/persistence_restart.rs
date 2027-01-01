use super::super::super::tests::fixture::Fixture;
use crate::{
    ActiveDocumentView, AppGroupStore, BootstrapClipboard, BootstrapEvent, BootstrapSource,
    CallerOwnedDocuments, TextAccessPolicy, WorkspaceBootstrap, WorkspaceBootstrapInput,
    WorkspaceSaveInput,
};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub(super) fn assert_group(
    fixture: &Fixture,
    id: &str,
    name: &str,
    color: &str,
    members: &[PathBuf],
    unchanged_file_bytes: &[u8],
) -> TestResult {
    let restarted = WorkspaceBootstrap::restore(restart_input(fixture)?)?;
    assert!(
        restarted
            .report
            .events
            .iter()
            .any(|event| matches!(event, BootstrapEvent::Source(BootstrapSource::State)))
    );
    let view = restarted.owner.view();
    let group = view
        .groups
        .groups()
        .iter()
        .find(|group| group.id == id)
        .ok_or("reopened group")?;
    assert_group_values(group, id, name, color, members)?;
    let active = members.last().ok_or("active member")?;
    assert!(matches!(&view.active, ActiveDocumentView::Text { path, .. } if path == active));
    assert_eq!(fs::read(active)?, unchanged_file_bytes);
    Ok(())
}

fn assert_group_values(
    group: &crate::TextTabGroup,
    id: &str,
    name: &str,
    color: &str,
    members: &[PathBuf],
) -> TestResult {
    let expected = members
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    assert_eq!(group.id, id);
    assert_eq!(group.name, name);
    assert_eq!(group.color_hex, color);
    assert_eq!(group.members, expected);
    Ok(())
}

fn restart_input(fixture: &Fixture) -> TestResult<WorkspaceBootstrapInput> {
    let root = fixture.directory.path();
    let mut settings: Value = serde_json::from_slice(&fs::read(root.join("settings.json"))?)?;
    settings["workspace"]["restore_session"] = json!(true);
    settings["workspace"]["open_workspace_in_tabs"] = json!(true);
    settings["workspace"]["last_workspace"] = json!(root);
    let global = serde_json::from_slice(&fs::read(root.join("global.json"))?)?;
    Ok(WorkspaceBootstrapInput {
        documents: CallerOwnedDocuments::try_from_complete_documents(settings, global)?,
        store: AppGroupStore::new(root.join("settings.json"), root.join("global.json")),
        workspace: WorkspaceSaveInput {
            root: Some(root.to_owned()),
            ..Default::default()
        },
        policy: TextAccessPolicy { read_only: false },
        persistent_snapshot: Vec::new(),
        clipboard: BootstrapClipboard::Disabled,
    })
}
