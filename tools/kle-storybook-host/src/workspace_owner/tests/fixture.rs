use super::expected::ExpectedRegistry;
use super::{TestResult, capture::HostCapture};
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use crate::{
    AppGroupStore, CallerOwnedDocuments, DocumentSelectionOutcome, FunctionalEditorHost,
    SelectionIntent, TextAccessPolicy, TextDocumentRegistry, TextTabGroup, TextTabGroups,
    WorkspaceAppOwner, WorkspaceNavigationCoordinator, WorkspaceOwnerContext, WorkspaceSaveInput,
};
use katana_language_editor::markdown::MarkdownOperation;
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
};

type DiskSnapshot = Vec<(PathBuf, Vec<u8>)>;

const FIXTURE_PATH_COUNT: usize = 5;
const A_SLOT: usize = 0;
const B_SLOT: usize = 2;
pub(in crate::workspace_owner) const C_SLOT: usize = 3;
pub(in crate::workspace_owner) const D_SLOT: usize = 4;
const RAW_INVALID_INDEX: usize = 91;
pub(super) const OPAQUE_SETTINGS_NUMBER: u64 = 7;

pub(in crate::workspace_owner) struct Fixture {
    pub owner: WorkspaceAppOwner,
    pub paths: [PathBuf; FIXTURE_PATH_COUNT],
    pub(super) originals: Vec<HostCapture>,
    pub directory: tempfile::TempDir,
    pub expected: ExpectedRegistry,
}

impl Fixture {
    pub fn new(active: Option<usize>, dirty: bool) -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let root = directory.path();
        let paths = ["a.md", "missing.md", "b.md", "c.md", "d.md"].map(|p| root.join(p));
        for index in [A_SLOT, B_SLOT, C_SLOT, D_SLOT] {
            fs::write(&paths[index], format!("file {index}\n"))?;
        }
        let mut registry = TextDocumentRegistry::new();
        let a = FunctionalEditorHost::with_file(&paths[0], false)?;
        if dirty {
            a.shared()
                .borrow_mut()
                .apply_operation(MarkdownOperation::Heading1)?;
        }
        let b = FunctionalEditorHost::with_file(&paths[2], true)?;
        let originals = [&a, &b].into_iter().map(HostCapture::new).collect();
        Records::push(&mut registry, &paths[0], false, Payload::Text(a));
        Records::push(&mut registry, &paths[1], false, Payload::Unloaded);
        Records::push(&mut registry, &paths[2], false, Payload::Text(b));
        Records::active(&mut registry, active);
        let context = Self::context(root, &paths[0])?;
        let nav = WorkspaceNavigationCoordinator::owner_test_registry(registry);
        Ok(Self {
            owner: WorkspaceAppOwner::new(nav, context),
            paths,
            originals,
            directory,
            expected: ExpectedRegistry::initial(active),
        })
    }

    fn context(root: &Path, member: &Path) -> TestResult<WorkspaceOwnerContext> {
        let settings = json!({"workspace":{"open_tabs":[],"active_tab_idx":RAW_INVALID_INDEX},
            "behavior":{"confirm_close_dirty_tab":true},"keep":{"opaque":[OPAQUE_SETTINGS_NUMBER,"x"]}});
        let global =
            json!({"persisted":[],"histories":[],"open_workspace_tabs":[],"active_workspace":null});
        fs::write(root.join("settings.json"), serde_json::to_vec(&settings)?)?;
        fs::write(root.join("global.json"), serde_json::to_vec(&global)?)?;
        Ok(WorkspaceOwnerContext {
            groups: TextTabGroups::new(vec![TextTabGroup {
                id: "g".into(),
                name: "Group".into(),
                color_hex: "#112233".into(),
                collapsed: false,
                members: vec![member.to_string_lossy().into_owned()],
            }]),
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

    pub fn foreground(&mut self, index: usize) -> TestResult<DocumentSelectionOutcome> {
        let report = self
            .owner
            .select_document(&self.paths[index], SelectionIntent::Foreground)?;
        report.binding_epoch?;
        Ok(report.outcome.outcome)
    }

    pub fn unchanged_hosts(&self) -> TestResult {
        let layout = Records::capture(self.owner.coordinator.registry_for_owner());
        self.expected.check(self)?;
        for (captured, index) in self.originals.iter().zip([A_SLOT, B_SLOT]) {
            captured.unchanged()?;
            if self.expected.deleted.contains(&index) {
                assert!(!layout.slots.iter().any(|s| s.path == self.paths[index]));
            } else {
                let slot = layout
                    .slots
                    .iter()
                    .find(|s| s.path == self.paths[index])
                    .ok_or("required original host disappeared")?;
                match &slot.payload {
                    Payload::Text(host) => captured.same_host(host)?,
                    Payload::Unloaded => return Err("loaded original became unloaded".into()),
                }
            }
        }
        Ok(())
    }

    pub fn epoch(&self) -> TestResult<u64> {
        Ok(self.owner.view().binding_epoch?)
    }

    pub fn retained_original(&self, original: usize, path: usize) -> TestResult {
        let layout = Records::capture(self.owner.coordinator.registry_for_owner());
        let slot = layout
            .slots
            .iter()
            .find(|s| s.path == self.paths[path])
            .ok_or("required retained original")?;
        match &slot.payload {
            Payload::Text(host) => self.originals[original].same_host(host),
            Payload::Unloaded => Err("retained original became unloaded".into()),
        }
    }

    pub fn disk(&self) -> TestResult<DiskSnapshot> {
        let mut output = Vec::new();
        Self::collect_files(self.directory.path(), &mut output)?;
        output.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(output)
    }

    fn collect_files(root: &Path, output: &mut DiskSnapshot) -> TestResult {
        for entry in fs::read_dir(root)? {
            let path = entry?.path();
            if path.is_dir() {
                output.push((path.clone(), Vec::new()));
                Self::collect_files(&path, output)?;
            } else {
                output.push((path.clone(), fs::read(path)?));
            }
        }
        Ok(())
    }

    pub fn saved(&self) -> TestResult<serde_json::Value> {
        Ok(serde_json::from_slice(&fs::read(
            self.directory.path().join("settings.json"),
        )?)?)
    }
}
