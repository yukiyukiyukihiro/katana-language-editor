use super::{TestResult, render::RenderDriver, transport};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, KucOpaqueHostEffectBatch,
};
use kle_storybook_host::{
    AppGroupStore, CallerOwnedDocuments, FunctionalEditorHost, TextAccessPolicy, TextTabGroups,
    WorkspaceAppOwner, WorkspaceEffectLog, WorkspaceGlobalOperation, WorkspaceLeaseProvider,
    WorkspaceNavigationCoordinator, WorkspaceOwnerContext, WorkspaceSaveInput,
};
use std::{cell::RefCell, path::PathBuf, rc::Rc};

#[path = "fixture/focus.rs"]
mod focus;
#[path = "fixture/input.rs"]
mod input;
#[path = "fixture/setup.rs"]
mod setup;

pub struct Case {
    pub host: FunctionalEditorHost,
    pub log: WorkspaceEffectLog,
    pub path: PathBuf,
    provider: WorkspaceLeaseProvider,
    root: EguiTextCommandSurfaceHostRoot,
    context: egui::Context,
    _directory: tempfile::TempDir,
}

impl Case {
    pub fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("a.md");
        std::fs::write(&path, "original text")?;
        let mut coordinator = WorkspaceNavigationCoordinator::new();
        coordinator.select_filename(&path, false)?;
        let host = coordinator.active_host().ok_or("missing host")?.clone();
        let owner = WorkspaceAppOwner::new(coordinator, setup::context(directory.path())?);
        let mut provider = WorkspaceLeaseProvider::new(Rc::new(RefCell::new(owner)));
        let log = provider.effect_log()?;
        let root = setup::make_root(&mut provider)?;
        let context = egui::Context::default();
        context.enable_accesskit();
        let mut case = Self {
            host,
            log,
            path,
            provider,
            root,
            context,
            _directory: directory,
        };
        case.focus()?;
        case.seed_dirty()?;
        Ok(case)
    }

    fn seed_dirty(&mut self) -> TestResult {
        let (frame, output) = RenderDriver::render(
            &self.context,
            &mut self.root,
            vec![egui::Event::Text("unsaved ".into())],
        )?;
        output.drop_without_applying_deltas();
        transport::Dispatch::forward(frame)?;
        focus::drain_applied(&self.log)?;
        assert!(self.host.state().dirty);
        self.root = setup::make_root(&mut self.provider)?;
        self.focus()
    }

    pub fn read(&self) -> TestResult<String> {
        Ok(std::fs::read_to_string(&self.path)?)
    }

    pub fn capture(&self) -> TestResult<KucOpaqueHostEffectBatch> {
        self.provider.reset_prepared_activity();
        let effect = self
            .provider
            .prepare_global_operation(WorkspaceGlobalOperation::Save)?;
        assert!(!self.provider.prepared_activity());
        effect.ok_or_else(|| "missing save effect".into())
    }

    fn focus(&mut self) -> TestResult {
        let (frame, output) = RenderDriver::render(&self.context, &mut self.root, Vec::new())?;
        let target = focus::target(&output)?;
        output.drop_without_applying_deltas();
        transport::Dispatch::forward(frame)?;
        let (frame, output) = RenderDriver::render(
            &self.context,
            &mut self.root,
            vec![focus::focus_event(target)],
        )?;
        focus::assert_focused(&output, target)?;
        output.drop_without_applying_deltas();
        transport::Dispatch::forward(frame)?;
        focus::drain_applied(&self.log)?;
        Ok(())
    }

    pub fn input(&mut self, save: KucOpaqueHostEffectBatch, disk_before: &str) -> TestResult {
        input::run(self, save, disk_before)
    }
}

pub(super) fn context(root: &std::path::Path) -> TestResult<WorkspaceOwnerContext> {
    let settings = serde_json::json!({"workspace":{"open_tabs":[],"active_tab_idx":0}});
    let global = serde_json::json!({"persisted":[],"histories":[],"open_workspace_tabs":[],"active_workspace":null});
    std::fs::write(root.join("settings.json"), serde_json::to_vec(&settings)?)?;
    std::fs::write(root.join("global.json"), serde_json::to_vec(&global)?)?;
    Ok(WorkspaceOwnerContext {
        groups: TextTabGroups::new(Vec::new()),
        store: AppGroupStore::new(root.join("settings.json"), root.join("global.json")),
        documents: CallerOwnedDocuments::try_from_complete_documents(settings, global)?,
        workspace: WorkspaceSaveInput {
            root: Some(root.to_owned()),
            ..Default::default()
        },
        settings_save_error: None,
        policy: TextAccessPolicy { read_only: false },
    })
}
