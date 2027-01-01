use crate::host_types::StorybookHost;
use crate::host_types_runtime::WorkspaceLifecycle;
use kle_storybook_host::{
    AppGroupStore, BootstrapClipboard, CallerOwnedDocuments, TextAccessPolicy, WorkspaceBootstrap,
    WorkspaceBootstrapInput, WorkspaceSaveInput,
};
use std::{error::Error, path::Path};

impl StorybookHost {
    pub(crate) fn read_only_contract_workspace(root: &Path) -> Result<Self, Box<dyn Error>> {
        let bootstrap = read_only_bootstrap(root)?;
        Ok(Self::with_workspace(WorkspaceLifecycle::from_bootstrap(
            bootstrap,
        )?)?)
    }
}

fn read_only_bootstrap(root: &Path) -> Result<WorkspaceBootstrap, Box<dyn Error>> {
    let settings = serde_json::json!({
        "workspace": {"restore_session": true, "open_workspace_in_tabs": true,
            "last_workspace": root, "open_tabs": [root.join("document.md")], "active_tab_idx": 0},
        "behavior": {"confirm_close_dirty_tab": true}, "opaque": ["keep"]
    });
    let global = serde_json::json!({
        "persisted": [], "histories": [], "open_workspace_tabs": [], "active_workspace": null
    });
    std::fs::write(root.join("settings.json"), serde_json::to_vec(&settings)?)?;
    std::fs::write(root.join("global.json"), serde_json::to_vec(&global)?)?;
    Ok(WorkspaceBootstrap::restore(WorkspaceBootstrapInput {
        documents: CallerOwnedDocuments::try_from_complete_documents(settings, global)?,
        store: AppGroupStore::new(root.join("settings.json"), root.join("global.json")),
        workspace: WorkspaceSaveInput {
            root: Some(root.into()),
            ..WorkspaceSaveInput::default()
        },
        policy: TextAccessPolicy { read_only: true },
        persistent_snapshot: Vec::new(),
        clipboard: BootstrapClipboard::System,
    })?)
}
