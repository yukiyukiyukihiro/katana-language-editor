use super::super::{adapter, demo_documents, demo_seed};
use super::{Fixture, TestResult};
use crate::host_types::StorybookHost;
use crate::host_types_runtime::host_workspace::diagnostics::DiagnosticRecord;
use kle_storybook_host::{
    AppGroupStore, BootstrapClipboard, TextAccessPolicy, WorkspaceBootstrapInput,
    WorkspaceSaveInput,
};
use serde_json::Value;
use std::path::PathBuf;

impl Fixture {
    pub(super) fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let config = directory.path().join(".kle-demo");
        demo_seed::prepare_directory(&config)?;
        let store = AppGroupStore::new(config.join("settings.json"), config.join("global.json"));
        Ok(Self {
            directory,
            store,
            config,
        })
    }

    pub(super) fn write(&self, name: &str, value: &Value) -> TestResult {
        std::fs::write(self.config.join(name), serde_json::to_vec(value)?)?;
        Ok(())
    }

    pub(super) fn read(&self, name: &str) -> TestResult<Value> {
        Ok(serde_json::from_slice(&std::fs::read(
            self.config.join(name),
        )?)?)
    }

    pub(super) fn start(
        &self,
        persistent_snapshot: Vec<(String, String)>,
    ) -> TestResult<StorybookHost> {
        let documents = demo_documents::read_or_create(self.directory.path(), &self.config)?;
        let workspace = adapter::start(WorkspaceBootstrapInput {
            documents,
            store: self.store.clone(),
            workspace: WorkspaceSaveInput {
                root: Some(self.directory.path().into()),
                ..WorkspaceSaveInput::default()
            },
            policy: TextAccessPolicy { read_only: false },
            persistent_snapshot,
            clipboard: BootstrapClipboard::Disabled,
        })?;
        Ok(StorybookHost::with_workspace(workspace)?)
    }

    pub(super) fn bootstrap(
        host: &StorybookHost,
    ) -> TestResult<&kle_storybook_host::WorkspaceBootstrapReport> {
        host.diagnostics
            .delivered()
            .into_iter()
            .find_map(|sample| match &sample.record {
                DiagnosticRecord::Bootstrap(report) => Some(report),
                _ => None,
            })
            .ok_or_else(|| "delivered bootstrap".into())
    }

    pub(super) fn state_path(&self) -> TestResult<PathBuf> {
        Ok(self.store.workspace_state_path(self.directory.path())?)
    }

    pub(super) fn session(&self, value: &Value) -> TestResult {
        let path = self.state_path()?;
        std::fs::create_dir_all(path.parent().ok_or("state parent")?)?;
        std::fs::write(path, serde_json::to_vec(value)?)?;
        Ok(())
    }
}
