use crate::{
    AppGroupStore, CallerOwnedDocuments, TextAccessPolicy, TextDocumentRegistry, TextTabGroups,
    WorkspaceAppOwner, WorkspaceNavigationCoordinator, WorkspaceOwnerContext, WorkspaceSaveInput,
};
use serde_json::{Value, json};
use std::{fs, path::Path};

pub(super) fn write<const N: usize>(root: &Path, names: [&str; N]) -> std::io::Result<()> {
    for name in names {
        fs::write(root.join(name), "fixture")?;
    }
    Ok(())
}

pub(super) fn owner(
    root: &Path,
    settings: Value,
) -> Result<WorkspaceAppOwner, Box<dyn std::error::Error>> {
    build(Some(root.to_path_buf()), settings)
}

pub(super) fn owner_without_root(
    root: &Path,
) -> Result<WorkspaceAppOwner, Box<dyn std::error::Error>> {
    let mut owner = owner(
        root,
        json!({"workspace": {"open_tabs": [], "active_tab_idx": 0}}),
    )?;
    owner.context.workspace.root = None;
    Ok(owner)
}

fn build(
    root: Option<std::path::PathBuf>,
    settings: Value,
) -> Result<WorkspaceAppOwner, Box<dyn std::error::Error>> {
    let (store, documents) = stored_documents(root.as_deref().ok_or("fixture root")?, settings)?;
    let context = WorkspaceOwnerContext {
        groups: TextTabGroups::new(Vec::new()),
        store,
        documents,
        workspace: WorkspaceSaveInput {
            root,
            ..Default::default()
        },
        settings_save_error: None,
        policy: TextAccessPolicy { read_only: false },
    };
    Ok(WorkspaceAppOwner::new(
        WorkspaceNavigationCoordinator::owner_test_registry(TextDocumentRegistry::new()),
        context,
    ))
}

fn stored_documents(
    root: &Path,
    settings: Value,
) -> Result<(AppGroupStore, CallerOwnedDocuments), Box<dyn std::error::Error>> {
    let global = json!({"persisted": [], "histories": [], "open_workspace_tabs": [], "active_workspace": null});
    let store_directory = root
        .is_dir()
        .then_some(root)
        .or_else(|| root.parent())
        .ok_or("fixture store root")?;
    let settings_path = store_directory.join(".test-settings.json");
    let global_path = store_directory.join(".test-global.json");
    fs::write(&settings_path, serde_json::to_vec(&settings)?)?;
    fs::write(&global_path, serde_json::to_vec(&global)?)?;
    let settings = with_workspace_defaults(settings);
    Ok((
        AppGroupStore::new(settings_path, global_path),
        CallerOwnedDocuments::try_from_complete_documents(settings, global)?,
    ))
}

fn with_workspace_defaults(mut settings: Value) -> Value {
    let workspace = settings.as_object_mut().and_then(|root| {
        root.entry("workspace")
            .or_insert_with(|| json!({}))
            .as_object_mut()
    });
    if let Some(workspace) = workspace {
        workspace.entry("open_tabs").or_insert_with(|| json!([]));
        workspace
            .entry("active_tab_idx")
            .or_insert_with(|| json!(0));
    }
    settings
}
