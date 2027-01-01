use super::{Fixture, StorybookWindowApp, TestResult};
use crate::host_types::StorybookHost;
use crate::host_types_runtime::WorkspaceLifecycle;
use kle_storybook_host::{ActiveDocumentView, WorkspaceAppOwner};
use kle_storybook_host::{AppGroupStore, BootstrapClipboard, CallerOwnedDocuments};
use kle_storybook_host::{TextAccessPolicy, WorkspaceBootstrapInput, WorkspaceSaveInput};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

impl Fixture {
    pub(super) fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let paths: Vec<_> = ["a.md", "b.md", "c.md", "d.md", "e.md"]
            .iter()
            .map(|name| directory.path().join(name))
            .collect();
        for (index, path) in paths.iter().enumerate() {
            std::fs::write(path, format!("document {index}"))?;
        }
        let bootstrap = bootstrap(directory.path(), &paths[0])?;
        let host = StorybookHost::with_workspace(WorkspaceLifecycle::from_bootstrap(bootstrap)?)?;
        let app = StorybookWindowApp {
            host,
            frame_limit: None,
            frames_rendered: 0,
            lifecycle_error: Arc::new(Mutex::new(None)),
            coordinator: Default::default(),
        };
        Ok(Self {
            directory,
            app,
            paths,
        })
    }

    pub(super) fn owner(&self) -> TestResult<std::cell::Ref<'_, WorkspaceAppOwner>> {
        Ok(self
            .app
            .host
            .workspace
            .as_ref()
            .ok_or("workspace")?
            .owner
            .try_borrow()?)
    }

    pub(super) fn enqueue(&mut self, indices: &[usize]) -> TestResult {
        let members = indices
            .iter()
            .map(|index| self.paths[*index].clone())
            .collect();
        let workspace = self.app.host.workspace.as_ref().ok_or("workspace")?;
        let result = workspace
            .owner
            .try_borrow_mut()?
            .add_group_and_open("demo", members)?;
        result.binding_epoch?;
        result.outcome.save_before_open?;
        Ok(())
    }

    pub(super) fn pending(&self) -> TestResult<Vec<PathBuf>> {
        Ok(self.owner()?.view().pending)
    }

    pub(super) fn assert_source_and_active(&self) -> TestResult {
        for (index, path) in self.paths.iter().enumerate() {
            assert_eq!(std::fs::read_to_string(path)?, format!("document {index}"));
        }
        assert!(matches!(
            self.owner()?.view().active,
            ActiveDocumentView::Text { .. }
        ));
        Ok(())
    }

    pub(super) fn settings(&self) -> TestResult<Value> {
        Ok(serde_json::from_slice(&std::fs::read(
            self.directory.path().join("settings.json"),
        )?)?)
    }

    pub(super) fn assert_persisted_opaque(&self) -> TestResult {
        self.assert_source_and_active()?;
        assert_eq!(self.settings()?["opaque"], serde_json::json!([7, "keep"]));
        assert_eq!(
            self.settings()?["workspace"]["open_tabs"],
            serde_json::json!(self.paths)
        );
        let store = AppGroupStore::new(
            self.directory.path().join("settings.json"),
            self.directory.path().join("global.json"),
        );
        let state = store.workspace_state_path(self.directory.path())?;
        let session: Value = serde_json::from_slice(&std::fs::read(state)?)?;
        let expected: Vec<_> = self
            .paths
            .iter()
            .map(|path| serde_json::json!({"path": path, "pinned": false}))
            .collect();
        assert_eq!(session["tabs"], serde_json::json!(expected));
        assert_eq!(session["active_path"], serde_json::json!(self.paths[1]));
        assert_eq!(session["version"], 2);
        Ok(())
    }
}

fn bootstrap(
    root: &std::path::Path,
    first: &std::path::Path,
) -> TestResult<kle_storybook_host::WorkspaceBootstrap> {
    Ok(kle_storybook_host::WorkspaceBootstrap::restore(
        WorkspaceBootstrapInput {
            documents: documents(root, first)?,
            store: AppGroupStore::new(root.join("settings.json"), root.join("global.json")),
            workspace: WorkspaceSaveInput {
                root: Some(root.into()),
                ..WorkspaceSaveInput::default()
            },
            policy: TextAccessPolicy { read_only: false },
            persistent_snapshot: Vec::new(),
            clipboard: BootstrapClipboard::Disabled,
        },
    )?)
}

fn documents(root: &std::path::Path, first: &std::path::Path) -> TestResult<CallerOwnedDocuments> {
    Ok(CallerOwnedDocuments::try_from_complete_documents(
        json!({
            "workspace": { "restore_session": true, "open_workspace_in_tabs": true,
                "last_workspace": root, "open_tabs": [first], "active_tab_idx": 0 },
            "behavior": { "confirm_close_dirty_tab": true }, "opaque": [7, "keep"]
        }),
        json!({ "persisted": [], "histories": [], "open_workspace_tabs": [],
        "active_workspace": null, "opaque": { "keep": true } }),
    )?)
}
