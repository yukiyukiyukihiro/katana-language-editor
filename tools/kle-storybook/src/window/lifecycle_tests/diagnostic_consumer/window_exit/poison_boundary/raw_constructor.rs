use super::{FailureResultExt, StorybookRootError, TestResult};
use crate::host_types::StorybookHost;
use crate::host_types_runtime::WorkspaceLifecycle;
use kle_storybook_host::{
    AppGroupStore, BootstrapClipboard, CallerOwnedDocuments, TextAccessPolicy, WorkspaceBootstrap,
    WorkspaceBootstrapInput, WorkspaceSaveInput,
};
use serde_json::json;
use std::{fs::File, path::Path, rc::Rc};

pub(super) struct RawConstructor;

impl RawConstructor {
    pub(super) fn failure(path: &Path) -> TestResult<StorybookRootError> {
        let workspace = Self::workspace(path)?;
        let owner = Rc::clone(&workspace.owner);
        let weak = Rc::downgrade(&owner);
        let borrow = owner.try_borrow_mut()?;
        let log = path.join("raw-constructor.log");
        let writer = File::create(&log)?;
        let error =
            StorybookHost::with_workspace_and_diagnostic_writer(workspace, Box::new(writer))
                .require_failure("real retained provider borrow must fail")?;
        drop(borrow);
        drop(owner);
        assert!(weak.upgrade().is_none());
        assert!(!std::fs::read(log)?.is_empty());
        Ok(error)
    }

    fn workspace(path: &Path) -> TestResult<WorkspaceLifecycle> {
        let root = std::fs::canonicalize(path)?;
        let bootstrap = WorkspaceBootstrap::restore(Self::input(&root)?)?;
        let mut workspace = WorkspaceLifecycle::from_bootstrap(bootstrap)?;
        workspace.configure_search_dialog()?;
        Ok(workspace)
    }

    fn input(path: &Path) -> TestResult<WorkspaceBootstrapInput> {
        Ok(WorkspaceBootstrapInput {
            documents: Self::documents(path)?,
            store: AppGroupStore::new(path.join("settings.json"), path.join("global.json")),
            workspace: WorkspaceSaveInput {
                root: Some(path.to_path_buf()),
                ..WorkspaceSaveInput::default()
            },
            policy: TextAccessPolicy { read_only: true },
            persistent_snapshot: Vec::new(),
            clipboard: BootstrapClipboard::Disabled,
        })
    }

    fn documents(path: &Path) -> TestResult<CallerOwnedDocuments> {
        let settings = json!({"workspace": {
            "restore_session": false, "open_workspace_in_tabs": false,
            "last_workspace": path, "open_tabs": [], "active_tab_idx": null
        }});
        let global = json!({
            "persisted": [], "histories": [], "open_workspace_tabs": [],
            "active_workspace": null
        });
        Ok(CallerOwnedDocuments::try_from_complete_documents(
            settings, global,
        )?)
    }
}
