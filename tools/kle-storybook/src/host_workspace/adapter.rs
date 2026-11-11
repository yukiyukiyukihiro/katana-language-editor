use super::{WorkspaceLifecycle, WorkspaceStartupError, demo_documents, demo_seed};
use kle_storybook_host::{AppGroupStore, BootstrapClipboard, TextAccessPolicy};
use kle_storybook_host::{WorkspaceBootstrap, WorkspaceBootstrapInput, WorkspaceSaveInput};
use std::path::Path;

pub(super) fn demo(directory: &Path) -> Result<WorkspaceLifecycle, WorkspaceStartupError> {
    std::fs::create_dir_all(directory)
        .map_err(|error| WorkspaceStartupError::io(directory, error))?;
    let root = std::fs::canonicalize(directory)
        .map_err(|error| WorkspaceStartupError::io(directory, error))?;
    let config = root.join(".kle-demo");
    demo_seed::prepare_directory(&config)?;
    let store = AppGroupStore::new(config.join("settings.json"), config.join("global.json"));
    demo_seed::reject_symlink(&config.join("workspaces"))?;
    let state = store
        .workspace_state_path(&root)
        .map_err(|error| WorkspaceStartupError::io(&config, error))?;
    demo_seed::reject_symlink(&state)?;
    let documents = demo_documents::read_or_create(&root, &config)?;
    start(WorkspaceBootstrapInput {
        documents,
        store,
        workspace: WorkspaceSaveInput {
            root: Some(root),
            ..WorkspaceSaveInput::default()
        },
        policy: TextAccessPolicy { read_only: false },
        persistent_snapshot: Vec::new(),
        clipboard: BootstrapClipboard::System,
    })
}

pub(super) fn start(
    input: WorkspaceBootstrapInput,
) -> Result<WorkspaceLifecycle, WorkspaceStartupError> {
    let bootstrap = WorkspaceBootstrap::restore(input).map_err(WorkspaceStartupError::Bootstrap)?;
    WorkspaceLifecycle::from_bootstrap(bootstrap)
}
