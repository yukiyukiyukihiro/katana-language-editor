use super::TestResult;
use crate::{
    AppGroupStore, CallerOwnedDocuments, GroupDocumentCreateReport, GroupDocumentOpenContext,
    TextAccessPolicy, TextTabGroups, WorkspaceNavigationCoordinator, WorkspaceSaveInput,
};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

#[path = "fixed_fixture/rich.rs"]
mod rich;

pub(super) struct FixedFixture {
    directory: tempfile::TempDir,
    nav: WorkspaceNavigationCoordinator,
    pub groups: TextTabGroups,
    store: AppGroupStore,
    documents: CallerOwnedDocuments,
    workspace: WorkspaceSaveInput,
    error: Option<String>,
}

impl FixedFixture {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let directory = tempfile::tempdir()?;
        let store = AppGroupStore::new(
            directory.path().join("settings.json"),
            directory.path().join("workspace.json"),
        );
        let documents = CallerOwnedDocuments::try_from_complete_documents(settings(), global())?;
        let workspace = WorkspaceSaveInput {
            root: Some("fixed-project".into()),
            temporary: false,
            expanded_directories: Default::default(),
        };
        Ok(Self {
            directory,
            nav: WorkspaceNavigationCoordinator::new(),
            groups: TextTabGroups::new(vec![]),
            store,
            documents,
            workspace,
            error: None,
        })
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.directory.path().join(name)
    }

    pub fn create(&mut self, timestamp: i64, member: PathBuf) -> GroupDocumentCreateReport {
        self.nav.create_group_at_timestamp(
            timestamp,
            String::new(),
            String::new(),
            vec![member],
            GroupDocumentOpenContext {
                groups: &mut self.groups,
                store: &self.store,
                documents: &mut self.documents,
                workspace: &mut self.workspace,
                settings_save_error: &mut self.error,
                policy: TextAccessPolicy { read_only: true },
            },
        )
    }

    pub fn assert_disk(&self, expected: Value) -> TestResult {
        self.assert_session(expected)?;
        self.assert_caller()?;
        Ok(())
    }

    fn assert_session(&self, expected: Value) -> TestResult {
        let mut session: Value = serde_json::from_slice(&fs::read(
            self.store
                .workspace_state_path(self.workspace.root.as_deref().ok_or("root")?)?,
        )?)?;
        let expanded = session
            .get_mut("expanded_directories")
            .and_then(Value::as_array_mut)
            .ok_or("expanded directories array")?;
        expanded.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
        assert_eq!(session["groups"], expected["groups"]);
        assert_eq!(session, expected);
        Ok(())
    }

    fn assert_caller(&self) -> TestResult {
        assert_eq!(
            serde_json::from_slice::<Value>(&fs::read(self.path("settings.json"))?)?,
            settings()
        );
        assert_eq!(self.documents.settings(), settings());
        assert_eq!(
            serde_json::from_slice::<Value>(&fs::read(self.path("workspace.json"))?)?,
            global()
        );
        assert_eq!(self.documents.global(), global());
        assert_eq!(self.error, None);
        assert!(self.nav.pending_document_opens().next().is_none());
        Ok(())
    }

    pub fn close(self) -> TestResult {
        self.directory.close()?;
        Ok(())
    }
}

fn settings() -> Value {
    json!({"workspace": {"open_tabs": [], "active_tab_idx": null},
        "future": [null, {"keep": true}]})
}

fn global() -> Value {
    json!({"persisted": [], "histories": [], "open_workspace_tabs": ["fixed-project"],
        "active_workspace": "fixed-project", "future": {"keep": [1, 2]}})
}
