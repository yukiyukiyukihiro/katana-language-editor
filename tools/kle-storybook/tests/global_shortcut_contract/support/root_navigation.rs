use super::TestResult;
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceRootEventBatchDispatchError,
    EguiTextCommandSurfaceRootEventTransport, EguiTextCommandSurfaceRootFactory,
    KucGlobalActionEvent, KucOpaqueHostEffectBatch, KucOpaqueHostEffectError,
    KucRootEventBatchDispatcher, KucRootEventBatchForwarder,
};
use katana_ui_core::{
    molecule::command_chrome::{
        CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
    },
    molecule::selection::ContextMenuEvent,
    text_surface::TextSurfaceEvent,
};
use kle_storybook_host::{
    AppGroupStore, CallerOwnedDocuments, TextAccessPolicy, TextTabGroups, WorkspaceAppOwner,
    WorkspaceLeaseProvider, WorkspaceNavigationCoordinator, WorkspaceOwnerContext,
    WorkspaceSaveInput,
};
use std::{cell::RefCell, rc::Rc};

pub struct RootCase {
    pub owner: Rc<RefCell<WorkspaceAppOwner>>,
    pub provider: WorkspaceLeaseProvider,
    pub root: EguiTextCommandSurfaceHostRoot,
    pub context: egui::Context,
    _directory: tempfile::TempDir,
}

impl RootCase {
    pub fn new(active: Option<usize>) -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("a.md");
        std::fs::write(&path, "file 0\n")?;
        let mut coordinator = WorkspaceNavigationCoordinator::new();
        if active.is_some() {
            coordinator.select_filename(&path, false)?;
        }
        let owner = Rc::new(RefCell::new(WorkspaceAppOwner::new(
            coordinator,
            context(directory.path())?,
        )));
        let mut provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
        let lease = provider
            .retain_lease()
            .map_err(|error| format!("{error:?}"))?;
        let root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease)
            .map_err(|error| format!("{error:?}"))?;
        let context = egui::Context::default();
        context.enable_accesskit();
        Ok(Self {
            owner,
            provider,
            root,
            context,
            _directory: directory,
        })
    }
}

fn context(root: &std::path::Path) -> TestResult<WorkspaceOwnerContext> {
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

pub struct Dispatch;
impl KucRootEventBatchForwarder for Dispatch {
    type Error = EguiTextCommandSurfaceRootEventBatchDispatchError<std::convert::Infallible>;
    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        transport.dispatch_once(self).map(|_| ())
    }
}
impl KucRootEventBatchDispatcher for Dispatch {
    type Error = std::convert::Infallible;
    fn dispatch_global_action_events(
        &mut self,
        _: Vec<KucGlobalActionEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_text_events(&mut self, _: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_toolbar_events(
        &mut self,
        _: Vec<CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_floating_events(
        &mut self,
        _: Vec<FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_search_events(
        &mut self,
        _: Vec<CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_context_menu_events(
        &mut self,
        _: Vec<ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn consume_opaque_host_effect_batch(
        &mut self,
        effect: KucOpaqueHostEffectBatch,
    ) -> Result<(), KucOpaqueHostEffectError> {
        effect.consume_once()
    }
}
