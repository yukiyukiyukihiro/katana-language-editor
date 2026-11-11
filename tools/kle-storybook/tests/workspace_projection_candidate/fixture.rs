use super::{TestResult, root::RootSession};
use kle_storybook_host::{
    AppGroupStore, CallerOwnedDocuments, FunctionalEditorHost, SelectionIntent, TextAccessPolicy,
    TextTabGroups, WorkspaceAppOwner, WorkspaceLeaseProvider, WorkspaceNavigationCoordinator,
    WorkspaceOwnerContext, WorkspaceSaveInput,
};
use serde_json::json;
use std::{cell::RefCell, fs, path::PathBuf, rc::Rc};

type DiskSnapshot = Vec<(PathBuf, Vec<u8>)>;

const DOCUMENT_COUNT: usize = 2;
pub(super) const A_SLOT: usize = 0;
pub(super) const B_SLOT: usize = 1;
pub(super) const TEXT_END: usize = 3;

pub(super) struct Fixture {
    pub owner: Rc<RefCell<WorkspaceAppOwner>>,
    pub provider: WorkspaceLeaseProvider,
    pub hosts: [FunctionalEditorHost; DOCUMENT_COUNT],
    pub paths: [PathBuf; DOCUMENT_COUNT],
    pub directory: tempfile::TempDir,
}

impl Fixture {
    pub fn new(readonly: bool) -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let paths = [directory.path().join("a.md"), directory.path().join("b.md")];
        for path in &paths {
            fs::write(path, "abc")?;
        }
        let mut nav = WorkspaceNavigationCoordinator::new();
        let b = open(&mut nav, &paths[B_SLOT], false)?;
        let a = open(&mut nav, &paths[A_SLOT], readonly)?;
        let context = context(directory.path())?;
        let owner = Rc::new(RefCell::new(WorkspaceAppOwner::new(nav, context)));
        let provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
        Ok(Self {
            owner,
            provider,
            hosts: [a, b],
            paths,
            directory,
        })
    }

    pub fn session(&mut self) -> TestResult<RootSession> {
        RootSession::new(&mut self.provider)
    }

    pub fn select(&self, index: usize) -> TestResult {
        self.owner
            .borrow_mut()
            .select_document(&self.paths[index], SelectionIntent::Foreground)?
            .binding_epoch?;
        Ok(())
    }

    pub fn disk(&self) -> TestResult<DiskSnapshot> {
        let mut files = Vec::new();
        collect(self.directory.path(), &mut files)?;
        files.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(files)
    }
}

fn open(
    nav: &mut WorkspaceNavigationCoordinator,
    path: &std::path::Path,
    readonly: bool,
) -> TestResult<FunctionalEditorHost> {
    nav.select_filename(path, readonly)?;
    Ok(nav.active_host().ok_or("active host")?.clone())
}

fn context(root: &std::path::Path) -> TestResult<WorkspaceOwnerContext> {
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

fn collect(root: &std::path::Path, output: &mut Vec<(PathBuf, Vec<u8>)>) -> TestResult {
    for entry in fs::read_dir(root)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, output)?;
        } else {
            output.push((path.clone(), fs::read(path)?));
        }
    }
    Ok(())
}
