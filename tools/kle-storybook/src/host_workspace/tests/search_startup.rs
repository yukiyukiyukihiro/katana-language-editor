use super::super::{WorkspaceStartupError, adapter, demo_documents};
use super::{TestResult, global};
use crate::host_types::StorybookHost;
use crate::host_types_runtime::host_workspace::diagnostics::DiagnosticRecord;
use crate::host_types_runtime::host_workspace::diagnostics::PrimaryFailure;
use crate::root_runtime::{AppDomainError, StorybookRootError};
use kle_storybook_host::{
    AppGroupStore, BootstrapClipboard, TextAccessPolicy, WorkspaceBootstrapInput,
    WorkspaceProjectionError, WorkspaceSaveInput, WorkspaceScanSetupError,
};
use serde_json::{Value, json};
use std::io::Read;
use std::path::PathBuf;

struct StartupFiles {
    _directory: tempfile::TempDir,
    config: PathBuf,
    root: PathBuf,
    store: AppGroupStore,
}

impl StartupFiles {
    fn new(root_exists: bool, max_depth: Value) -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let root = directory.path().join("workspace");
        if root_exists {
            std::fs::create_dir_all(&root)?;
        }
        let config = directory.path().join("config");
        std::fs::create_dir_all(&config)?;
        let store = AppGroupStore::new(config.join("settings.json"), config.join("global.json"));
        let settings = json!({ "workspace": { "restore_session": true,
            "open_workspace_in_tabs": true, "last_workspace": root,
            "open_tabs": [], "active_tab_idx": 0, "max_depth": max_depth },
            "behavior": { "confirm_close_dirty_tab": true } });
        std::fs::write(config.join("settings.json"), serde_json::to_vec(&settings)?)?;
        std::fs::write(config.join("global.json"), serde_json::to_vec(&global())?)?;
        Ok(Self {
            _directory: directory,
            config,
            root,
            store,
        })
    }

    fn host(&self) -> TestResult<StorybookHost> {
        let documents = demo_documents::read_or_create(&self.root, &self.config)?;
        let workspace = adapter::start(WorkspaceBootstrapInput {
            documents,
            store: self.store.clone(),
            workspace: WorkspaceSaveInput {
                root: Some(self.root.clone()),
                ..WorkspaceSaveInput::default()
            },
            policy: TextAccessPolicy { read_only: false },
            persistent_snapshot: Vec::new(),
            clipboard: BootstrapClipboard::Disabled,
        })?;
        let writer = std::fs::File::create(self.config.join("diagnostics.log"))?;
        StorybookHost::with_workspace_and_diagnostic_writer(workspace, Box::new(writer))
            .map_err(Into::into)
    }
}

fn startup_error(result: TestResult<StorybookHost>) -> TestResult<StorybookRootError> {
    result
        .err()
        .ok_or("workspace startup should fail")?
        .downcast::<StorybookRootError>()
        .map(|error| *error)
}

fn scan_error(error: &StorybookRootError) -> TestResult<&WorkspaceScanSetupError> {
    match &error.0.primary {
        PrimaryFailure::Domain(AppDomainError::WorkspaceStartup(
            WorkspaceStartupError::Projection(WorkspaceProjectionError::WorkspaceScan(error)),
        )) => Ok(error),
        _ => Err("expected typed workspace scan failure".into()),
    }
}

fn assert_bootstrap_preserved(error: &StorybookRootError, bytes: &[u8]) -> TestResult {
    let bootstrap = error
        .0
        .boundary
        .samples
        .iter()
        .find(|sample| matches!(&sample.record, DiagnosticRecord::Bootstrap(_)))
        .ok_or("bootstrap record in terminal boundary")?;
    assert!(bytes.starts_with(format!("{bootstrap:?}\n").as_bytes()));
    assert!(
        bytes
            .windows(b"Bootstrap(".len())
            .any(|part| part == b"Bootstrap(")
    );
    Ok(())
}

fn read_diagnostics(files: &StartupFiles) -> TestResult<Vec<u8>> {
    let mut file = std::fs::File::open(files.config.join("diagnostics.log"))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}

#[test]
fn invalid_search_configuration_retains_bootstrap_boundary_and_file_output() -> TestResult {
    let files = StartupFiles::new(true, json!("deep"))?;
    let error = startup_error(files.host())?;
    assert!(matches!(
        scan_error(&error)?,
        WorkspaceScanSetupError::Configuration(_)
    ));
    assert_bootstrap_preserved(&error, &read_diagnostics(&files)?)
}

#[test]
fn missing_search_root_retains_path_not_found_and_bootstrap_output() -> TestResult {
    let files = StartupFiles::new(false, json!(10))?;
    let error = startup_error(files.host())?;
    assert!(matches!(
        scan_error(&error)?,
        WorkspaceScanSetupError::UnreadableRoot { path, source }
            if path == &files.root && source.kind() == std::io::ErrorKind::NotFound
    ));
    assert_bootstrap_preserved(&error, &read_diagnostics(&files)?)
}
