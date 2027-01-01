use super::super::WorkspaceDialogLabels;
use crate::{
    AppGroupStore, CallerOwnedDocuments, TextAccessPolicy, TextDocumentRegistry, TextTabGroups,
    WorkspaceAppOwner, WorkspaceNavigationCoordinator, WorkspaceOwnerContext, WorkspaceSaveInput,
    WorkspaceSearchEntry, WorkspaceSearchSnapshot,
};
use katana_ui_core::egui::text_command_surface::{
    KucDialogControls, KucDialogTarget, SelectionDialogEvent, SelectionDialogOperation,
};
use serde_json::json;
use std::{error::Error, fs};

pub(super) type TestResult<T = ()> = Result<T, Box<dyn Error>>;

pub(super) struct Fixture {
    _directory: tempfile::TempDir,
    pub(super) owner: WorkspaceAppOwner,
    pub(super) snapshot: WorkspaceSearchSnapshot,
}

impl Fixture {
    pub(super) fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let root = directory.path().to_path_buf();
        let path = write_fixture_files(&root)?;
        let (settings, global) = fixture_state();
        let context = owner_context(&root, settings, global)?;
        let owner = WorkspaceAppOwner::new(
            WorkspaceNavigationCoordinator::owner_test_registry(TextDocumentRegistry::new()),
            context,
        );
        Ok(Self {
            _directory: directory,
            owner,
            snapshot: WorkspaceSearchSnapshot {
                root,
                tree: vec![WorkspaceSearchEntry::File(path)],
            },
        })
    }

    pub(super) fn saved_open_tabs(&self) -> TestResult<bool> {
        let saved: serde_json::Value =
            serde_json::from_slice(&fs::read(self.snapshot.root.join("settings.json"))?)?;
        Ok(saved["workspace"]["open_tabs"]
            .as_array()
            .is_some_and(|tabs| {
                tabs.iter().any(|path| {
                    path.as_str()
                        .is_some_and(|path| path.ends_with("source.md"))
                })
            }))
    }
}

fn write_fixture_files(root: &std::path::Path) -> TestResult<std::path::PathBuf> {
    let path = root.join("source.md");
    fs::write(&path, "first\nneedle\nlast\n")?;
    let (settings, global) = fixture_state();
    fs::write(root.join("settings.json"), serde_json::to_vec(&settings)?)?;
    fs::write(root.join("global.json"), serde_json::to_vec(&global)?)?;
    Ok(path)
}

fn fixture_state() -> (serde_json::Value, serde_json::Value) {
    let settings = json!({"workspace":{"open_tabs":[],"active_tab_idx":0},
            "behavior":{"confirm_close_dirty_tab":true}});
    let global =
        json!({"persisted":[],"histories":[],"open_workspace_tabs":[],"active_workspace":null});
    (settings, global)
}

fn owner_context(
    root: &std::path::Path,
    settings: serde_json::Value,
    global: serde_json::Value,
) -> TestResult<WorkspaceOwnerContext> {
    Ok(WorkspaceOwnerContext {
        groups: TextTabGroups::new(Vec::new()),
        store: AppGroupStore::new(root.join("settings.json"), root.join("global.json")),
        documents: CallerOwnedDocuments::try_from_complete_documents(settings, global)?,
        workspace: WorkspaceSaveInput {
            root: Some(root.to_path_buf()),
            ..Default::default()
        },
        settings_save_error: None,
        policy: TextAccessPolicy { read_only: false },
    })
}

pub(super) fn labels() -> WorkspaceDialogLabels {
    WorkspaceDialogLabels {
        filename: crate::FilenameDialogLabels {
            title: "Search".into(),
            mode: "Filename".into(),
            match_case: "Case".into(),
            match_word: "Word".into(),
            use_regex: "Regex".into(),
            controls: KucDialogControls {
                cancel: "Cancel".into(),
                select: "Select".into(),
                search: "Search".into(),
                include: "Include".into(),
                exclude: "Exclude".into(),
                clear_history: "Clear".into(),
                delete_history: "Delete".into(),
                empty: "Empty".into(),
            },
        },
        filename_query_hint: "Filename query".into(),
        filename_include_hint: "Include".into(),
        filename_exclude_hint: "Exclude".into(),
        markdown_mode: "Markdown".into(),
        markdown_query_hint: "Markdown query".into(),
        markdown_history_heading: "History".into(),
        markdown_line_prefix: "Ln ".into(),
    }
}

pub(super) fn mode(name: &[u8]) -> KucDialogTarget {
    KucDialogTarget::from_opaque_bytes(name)
}

pub(super) fn event(revision: u64, operation: SelectionDialogOperation) -> SelectionDialogEvent {
    SelectionDialogEvent {
        revision,
        occurrence: 1,
        operation,
    }
}

pub(super) fn query(revision: u64, selected_mode: &[u8], value: &str) -> SelectionDialogEvent {
    event(
        revision,
        SelectionDialogOperation::QueryChanged {
            mode: mode(selected_mode),
            value: value.into(),
        },
    )
}

pub(super) fn filename_target(revision: u64, index: u64) -> KucDialogTarget {
    KucDialogTarget::from_opaque_bytes([revision.to_be_bytes(), index.to_be_bytes()].concat())
}

pub(super) fn markdown_target(revision: u64, index: u64) -> KucDialogTarget {
    let mut bytes = b"markdown-result".to_vec();
    bytes.extend_from_slice(&revision.to_be_bytes());
    bytes.extend_from_slice(&index.to_be_bytes());
    KucDialogTarget::from_opaque_bytes(bytes)
}
