use super::{CALLER_OPAQUE_TAG, TEXT, TestResult, grant::NativeGrant, observation::Observations};
use crate::host_types::StorybookHost;
use crate::host_types_runtime::WorkspaceLifecycle;
use crate::window::StorybookWindowApp;
use kle_storybook_host::{AppGroupStore, BootstrapClipboard, CallerOwnedDocuments};
use kle_storybook_host::{TextAccessPolicy, WorkspaceSaveInput};
use kle_storybook_host::{WorkspaceAppOwner, WorkspaceBootstrap, WorkspaceBootstrapInput};
use serde_json::json;
use std::{
    cell::RefCell,
    fs::File,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, Mutex},
};

pub(super) struct Fixture {
    pub(super) directory: tempfile::TempDir,
    pub(super) sink: PathBuf,
    pub(super) app: StorybookWindowApp,
    pub(super) context: egui::Context,
    pub(super) receipts: Observations,
    pub(super) owner: Rc<RefCell<WorkspaceAppOwner>>,
    pub(super) root_identity: Option<String>,
    pub(super) focused_target: Option<egui::accesskit::NodeId>,
    pub(super) initial_deliveries: usize,
}

impl Fixture {
    pub(super) fn new(grant: &NativeGrant) -> TestResult<Self> {
        Self::with_ingest(grant, None)
    }

    pub(super) fn with_ingest(
        grant: &NativeGrant,
        ingest: Option<serde_json::Value>,
    ) -> TestResult<Self> {
        grant.verify()?;
        let directory = tempfile::Builder::new()
            .prefix("kle-d07-fixture-")
            .tempdir_in(&grant.runner_temp)?;
        let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            Self::build(&directory, ingest)
        }));
        match built {
            Ok(Ok(parts)) => Ok(Self::from_parts(directory, parts)),
            failed => super::image::cleanup::construction_failed(failed, directory),
        }
    }

    fn from_parts(directory: tempfile::TempDir, parts: FixtureParts) -> Self {
        let (app, owner, sink, receipts, initial_deliveries) = parts;
        let context = egui::Context::default();
        context.enable_accesskit();
        Self {
            directory,
            sink,
            app,
            context,
            receipts,
            owner,
            root_identity: None,
            focused_target: None,
            initial_deliveries,
        }
    }

    fn build(
        directory: &tempfile::TempDir,
        ingest: Option<serde_json::Value>,
    ) -> TestResult<FixtureParts> {
        let first = directory.path().join("a.md");
        std::fs::write(&first, TEXT)?;
        let bootstrap = bootstrap(directory.path(), &first, ingest)?;
        let workspace = WorkspaceLifecycle::from_bootstrap(bootstrap)?;
        let owner = Rc::clone(&workspace.owner);
        let sink = directory.path().join("diagnostic.log");
        let (host, initial_deliveries) = diagnostic_host(workspace, &sink)?;
        let (host, receipts) = Observations::install(host);
        Ok((window(host), owner, sink, receipts, initial_deliveries))
    }

    pub(super) fn workspace(&self) -> TestResult<&WorkspaceLifecycle> {
        Ok(self
            .app
            .host
            .workspace
            .as_ref()
            .ok_or("workspace unavailable")?)
    }
}

type FixtureParts = (
    StorybookWindowApp,
    Rc<RefCell<WorkspaceAppOwner>>,
    PathBuf,
    Observations,
    usize,
);

fn diagnostic_host(
    workspace: WorkspaceLifecycle,
    sink: &Path,
) -> TestResult<(StorybookHost, usize)> {
    let host = StorybookHost::with_workspace_and_diagnostic_writer(
        workspace,
        Box::new(File::create(sink)?),
    )?;
    let deliveries = host.diagnostics.delivered_count();
    assert_eq!(deliveries, 1);
    assert!(!std::fs::read(sink)?.is_empty());
    Ok((host, deliveries))
}

fn window(host: StorybookHost) -> StorybookWindowApp {
    StorybookWindowApp {
        host,
        frame_limit: None,
        frames_rendered: 0,
        lifecycle_error: Arc::new(Mutex::new(None)),
        coordinator: Default::default(),
    }
}

fn bootstrap(
    root: &Path,
    first: &Path,
    ingest: Option<serde_json::Value>,
) -> TestResult<WorkspaceBootstrap> {
    Ok(WorkspaceBootstrap::restore(WorkspaceBootstrapInput {
        documents: documents(root, first, ingest)?,
        store: AppGroupStore::new(root.join("settings.json"), root.join("global.json")),
        workspace: WorkspaceSaveInput {
            root: Some(root.into()),
            ..WorkspaceSaveInput::default()
        },
        policy: TextAccessPolicy { read_only: false },
        persistent_snapshot: Vec::new(),
        clipboard: BootstrapClipboard::System,
    })?)
}

fn documents(
    root: &Path,
    first: &Path,
    ingest: Option<serde_json::Value>,
) -> TestResult<CallerOwnedDocuments> {
    let mut settings = json!({ "workspace": { "restore_session": true, "open_workspace_in_tabs": true,
        "last_workspace": root, "open_tabs": [first], "active_tab_idx": 0 },
        "behavior": { "confirm_close_dirty_tab": true }, "opaque": [CALLER_OPAQUE_TAG, "keep"] });
    if let Some(ingest) = ingest {
        settings["ingest"] = ingest;
    }
    Ok(CallerOwnedDocuments::try_from_complete_documents(
        settings,
        json!({ "persisted": [], "histories": [], "open_workspace_tabs": [],
            "active_workspace": null, "opaque": { "keep": true } }),
    )?)
}
