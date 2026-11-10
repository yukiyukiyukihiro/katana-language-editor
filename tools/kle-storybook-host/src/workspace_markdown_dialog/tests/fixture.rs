use super::TestResult;
use crate::WorkspaceSearchSnapshot;
use crate::search_dialog_option::SearchDialogOption;
use katana_ui_core::egui::text_command_surface::{
    KucDialogTarget, SelectionDialogEvent, SelectionDialogOperation,
};
use std::{fs, path::PathBuf};

pub const REVISION: u64 = 7;

pub struct Fixture {
    _directory: tempfile::TempDir,
    pub path: PathBuf,
    pub text: String,
    pub snapshot: WorkspaceSearchSnapshot,
}

impl Fixture {
    pub fn new(text: &str) -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let root = directory.path().to_path_buf();
        let path = root.join("document.md");
        fs::write(&path, text)?;
        Ok(Self {
            snapshot: WorkspaceSearchSnapshot {
                root,
                tree: vec![crate::WorkspaceSearchEntry::File(path.clone())],
            },
            _directory: directory,
            path,
            text: text.to_owned(),
        })
    }
}

pub(in crate::workspace_markdown_dialog) fn mode() -> KucDialogTarget {
    crate::WorkspaceMarkdownDialogSession::mode_target()
}

pub(in crate::workspace_markdown_dialog) fn event(
    operation: SelectionDialogOperation,
) -> SelectionDialogEvent {
    SelectionDialogEvent {
        revision: REVISION,
        occurrence: 1,
        operation,
    }
}

pub(in crate::workspace_markdown_dialog) fn query(value: &str) -> SelectionDialogEvent {
    event(SelectionDialogOperation::QueryChanged {
        mode: mode(),
        value: value.to_owned(),
    })
}

pub(in crate::workspace_markdown_dialog) fn submit() -> SelectionDialogEvent {
    event(SelectionDialogOperation::SearchRequested { mode: mode() })
}

pub(in crate::workspace_markdown_dialog) fn option(
    option: SearchDialogOption,
    selected: bool,
) -> SelectionDialogEvent {
    event(SelectionDialogOperation::OptionChanged {
        mode: mode(),
        option: option.target(),
        selected,
    })
}
