use super::super::WorkspaceEffectScope;
use crate::event_batch::EventBatch;
use crate::{
    AppGroupStore, CallerOwnedDocuments, DocumentSelectionOutcome, FunctionalEditorHost,
    SelectionIntent, TextAccessPolicy, TextTabGroups, WorkspaceAppOwner, WorkspaceEffectLog,
    WorkspaceNavigationCoordinator, WorkspaceOwnerContext, WorkspaceSaveInput,
};
use katana_ui_core::{
    egui::text_command_surface::KucOpaqueHostEffectBatch, text_surface::TextSurfaceEvent,
};
use serde_json::json;
use std::{
    cell::RefCell,
    error::Error,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
};

pub(super) type TestResult<T = ()> = Result<T, Box<dyn Error>>;
type DiskSnapshot = Vec<(PathBuf, Vec<u8>)>;
const SELECTION_ANCHOR: usize = 3;
const SELECTION_FOCUS: usize = 2;

pub(super) struct ReplacementCase {
    pub owner: Rc<RefCell<WorkspaceAppOwner>>,
    pub old: FunctionalEditorHost,
    pub current: FunctionalEditorHost,
    pub log: WorkspaceEffectLog,
    pub stale: Option<KucOpaqueHostEffectBatch>,
    pub directory: tempfile::TempDir,
}

impl ReplacementCase {
    pub fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("a.md");
        fs::write(&path, "abc")?;
        let mut nav = WorkspaceNavigationCoordinator::new();
        nav.select_filename(&path, false)?;
        let old = nav.active_host().ok_or("old host missing")?.clone();
        *old.effect_error_slot().borrow_mut() = Some("old-notice".into());
        let owner = Rc::new(RefCell::new(WorkspaceAppOwner::new(
            nav,
            context(directory.path())?,
        )));
        let log = crate::WorkspaceLeaseProvider::new(Rc::clone(&owner)).effect_log()?;
        let stale = Some(selection_effect(&owner)?);
        let current = replace(&owner, &path)?;
        assert!(!Rc::ptr_eq(&old.shared(), &current.shared()));
        assert!(!Rc::ptr_eq(
            &old.effect_error_slot(),
            &current.effect_error_slot()
        ));
        *current.effect_error_slot().borrow_mut() = Some("new-notice".into());
        Ok(Self {
            owner,
            old,
            current,
            log,
            stale,
            directory,
        })
    }
}

pub(super) fn selection_effect(
    owner: &Rc<RefCell<WorkspaceAppOwner>>,
) -> TestResult<KucOpaqueHostEffectBatch> {
    let mut current = owner.try_borrow_mut()?;
    let revision = current.allocate_workspace_projection()?;
    let stamp = current.binding_stamp()?;
    let expected_edit = current
        .coordinator
        .active_host()
        .ok_or("active host missing")?
        .state()
        .revision;
    let scope =
        WorkspaceEffectScope::new(owner, stamp, revision, current.projection.outcome.clone());
    let batch = EventBatch {
        text: vec![TextSurfaceEvent::SelectionChanged {
            selection_start: SELECTION_ANCHOR,
            selection_end: SELECTION_FOCUS,
        }],
        toolbar: Vec::new(),
        search: Vec::new(),
    };
    Ok(scope.effect(expected_edit, batch))
}

fn replace(
    owner: &Rc<RefCell<WorkspaceAppOwner>>,
    path: &Path,
) -> TestResult<FunctionalEditorHost> {
    let mut current = owner.try_borrow_mut()?;
    let index = current
        .view()
        .raw_active_index
        .ok_or("old active missing")?;
    current.force_close_document(index)?.binding_epoch?;
    let result = current.select_document(path, SelectionIntent::Foreground)?;
    result.binding_epoch?;
    assert!(matches!(
        result.outcome.outcome,
        DocumentSelectionOutcome::OpenedText
    ));
    Ok(current
        .coordinator
        .active_host()
        .ok_or("replacement host missing")?
        .clone())
}

fn context(root: &Path) -> TestResult<WorkspaceOwnerContext> {
    let settings = json!({"workspace":{"open_tabs":[],"active_tab_idx":0},
        "behavior":{"confirm_close_dirty_tab":true}});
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

pub(super) fn disk(root: &Path) -> TestResult<DiskSnapshot> {
    let mut files = Vec::new();
    collect(root, &mut files)?;
    files.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}

fn collect(root: &Path, files: &mut DiskSnapshot) -> TestResult {
    for entry in fs::read_dir(root)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, files)?;
        } else {
            files.push((path.clone(), fs::read(path)?));
        }
    }
    Ok(())
}
