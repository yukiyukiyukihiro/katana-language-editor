use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use crate::{
    AppGroupStore, CallerOwnedDocuments, DocumentState, FunctionalEditorHost, TextAccessPolicy,
    TextDocumentRegistry, TextTabGroups, WorkspaceAppOwner, WorkspaceNavigationCoordinator,
    WorkspaceOwnerContext, WorkspaceSaveInput,
};
use serde_json::json;
use std::{error::Error, fs, path::PathBuf};

type DiskSnapshot = Vec<(PathBuf, Vec<u8>)>;

const HOST_COUNT: usize = 2;
const TEXT_SLOT: usize = 0;
const UNLOADED_SLOT: usize = 1;
const READONLY_SLOT: usize = 2;
const READONLY_HOST: usize = 1;

pub(in crate::workspace_owner::projection) struct Fixture {
    pub owner: WorkspaceAppOwner,
    pub hosts: [FunctionalEditorHost; HOST_COUNT],
    pub before: [DocumentState; HOST_COUNT],
    pub(in crate::workspace_owner::projection) directory: tempfile::TempDir,
}

impl Fixture {
    pub fn new(raw: Option<usize>) -> Result<Self, Box<dyn Error>> {
        let directory = tempfile::tempdir()?;
        let paths = ["a.md", "missing.md", "b.md"].map(|name| directory.path().join(name));
        fs::write(&paths[TEXT_SLOT], "abc")?;
        fs::write(&paths[READONLY_SLOT], "readonly")?;
        let hosts = [
            FunctionalEditorHost::with_file(&paths[TEXT_SLOT], false)?,
            FunctionalEditorHost::with_file(&paths[READONLY_SLOT], true)?,
        ];
        let registry = registry(&paths, &hosts, raw);
        for host in &hosts {
            *host.effect_error_slot().borrow_mut() = Some("existing notice".into());
        }
        let before = hosts.each_ref().map(FunctionalEditorHost::state);
        let context = context(directory.path())?;
        let owner = WorkspaceAppOwner::new(
            WorkspaceNavigationCoordinator::owner_test_registry(registry),
            context,
        );
        Ok(Self {
            owner,
            hosts,
            before,
            directory,
        })
    }

    pub fn disk(&self) -> Result<DiskSnapshot, Box<dyn Error>> {
        let mut disk = Vec::new();
        for entry in fs::read_dir(self.directory.path())? {
            let path = entry?.path();
            disk.push((path.clone(), fs::read(path)?));
        }
        disk.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(disk)
    }
}

fn registry(
    paths: &[PathBuf],
    hosts: &[FunctionalEditorHost; HOST_COUNT],
    raw: Option<usize>,
) -> TextDocumentRegistry {
    let mut registry = TextDocumentRegistry::new();
    Records::push(
        &mut registry,
        &paths[TEXT_SLOT],
        false,
        Payload::Text(hosts[TEXT_SLOT].clone()),
    );
    Records::push(
        &mut registry,
        &paths[UNLOADED_SLOT],
        false,
        Payload::Unloaded,
    );
    Records::push(
        &mut registry,
        &paths[READONLY_SLOT],
        false,
        Payload::Text(hosts[READONLY_HOST].clone()),
    );
    Records::active(&mut registry, raw);
    registry
}

fn context(root: &std::path::Path) -> Result<WorkspaceOwnerContext, Box<dyn Error>> {
    let settings = json!({"workspace":{"open_tabs":[],"active_tab_idx":0}});
    let global =
        json!({"persisted":[],"histories":[],"open_workspace_tabs":[],"active_workspace":null});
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
