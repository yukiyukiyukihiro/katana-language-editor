use super::super::super::{WorkspaceEffectLog, WorkspaceEffectScope};
use crate::{
    AppGroupStore, CallerOwnedDocuments, FunctionalEditorHost, TextAccessPolicy, TextTabGroups,
    WorkspaceAppOwner, WorkspaceNavigationCoordinator, WorkspaceOwnerContext, WorkspaceSaveInput,
};
use katana_ui_core::egui::text_command_surface::KucContextMenuEnabledResolverError;
use serde_json::json;
use std::{cell::RefCell, error::Error, fs, path::Path, rc::Rc};

pub(super) type TestResult<T = ()> = Result<T, Box<dyn Error>>;

pub(super) struct Fixture {
    pub(super) _directory: tempfile::TempDir,
    pub(super) owner: Rc<RefCell<WorkspaceAppOwner>>,
    pub(super) host: FunctionalEditorHost,
    pub(super) scope: WorkspaceEffectScope,
}

impl Fixture {
    pub(super) fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let (owner, host) = owner_and_host(directory.path())?;
        let scope = fixture_scope(&owner)?;
        Ok(Self {
            _directory: directory,
            owner,
            host,
            scope,
        })
    }

    pub(super) fn resolver(
        &self,
    ) -> impl FnMut(&str, bool) -> Result<bool, KucContextMenuEnabledResolverError> + 'static {
        self.scope
            .context_menu_enabled_resolver(self.host.state().revision, 0)
    }
}

fn owner_and_host(
    root: &Path,
) -> TestResult<(Rc<RefCell<WorkspaceAppOwner>>, FunctionalEditorHost)> {
    let first = root.join("first.md");
    fs::write(&first, "first")?;
    fs::write(root.join("second.md"), "second")?;
    let mut navigation = WorkspaceNavigationCoordinator::new();
    navigation.select_filename(&first, false)?;
    let host = navigation
        .active_host()
        .ok_or("active host missing")?
        .clone();
    let owner = Rc::new(RefCell::new(WorkspaceAppOwner::new(
        navigation,
        context(root)?,
    )));
    Ok((owner, host))
}

fn fixture_scope(owner: &Rc<RefCell<WorkspaceAppOwner>>) -> TestResult<WorkspaceEffectScope> {
    let owner_ref = owner.try_borrow()?;
    Ok(WorkspaceEffectScope::new(
        owner,
        owner_ref.binding_stamp()?,
        owner_ref.projection.revision,
        WorkspaceEffectLog::default(),
    ))
}

fn context(root: &Path) -> TestResult<WorkspaceOwnerContext> {
    let settings = json!({"workspace":{"open_tabs":[],"active_tab_idx":0}});
    let global =
        json!({"persisted":[],"histories":[],"open_workspace_tabs":[],"active_workspace":null});
    fs::write(root.join("settings.json"), serde_json::to_vec(&settings)?)?;
    fs::write(root.join("global.json"), serde_json::to_vec(&global)?)?;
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
