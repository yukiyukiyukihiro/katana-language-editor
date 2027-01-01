use super::super::{
    WorkspaceMarkdownDialogSession, WorkspaceMarkdownModeLabels, WorkspaceMarkdownModeProjection,
};
use crate::{WorkspaceSearchEntry, WorkspaceSearchSnapshot};
use katana_ui_core::egui::text_command_surface::{
    KucDialogTarget, SelectionDialogEvent, SelectionDialogOperation,
};
use std::{fs, path::PathBuf};

pub type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
const FIRST_OCCURRENCE: u64 = 1;
const FIRST_OPTION: usize = 0;
const SECOND_OPTION: usize = 1;
const THIRD_OPTION: usize = 2;

pub struct Support;

impl Support {
    pub const REVISION: u64 = 7;
    pub const STALE_REVISION: u64 = Self::REVISION + 1;

    pub fn project(
        session: &mut WorkspaceMarkdownDialogSession,
        fixture: &Fixture,
    ) -> TestResult<WorkspaceMarkdownModeProjection> {
        Ok(session.project_mode(Self::REVISION, Self::labels(), Some(&fixture.snapshot))?)
    }

    pub fn labels() -> WorkspaceMarkdownModeLabels<'static> {
        WorkspaceMarkdownModeLabels {
            mode: "Markdown label",
            match_case: "Case label",
            match_word: "Word label",
            use_regex: "Regex label",
            line_prefix: "Ln ",
        }
    }

    pub fn row_mode() -> KucDialogTarget {
        WorkspaceMarkdownDialogSession::mode_target()
    }

    pub fn selected(
        revision: u64,
        mode: KucDialogTarget,
        target: KucDialogTarget,
    ) -> SelectionDialogEvent {
        SelectionDialogEvent {
            revision,
            occurrence: FIRST_OCCURRENCE,
            operation: SelectionDialogOperation::ResultSelected { mode, target },
        }
    }

    pub fn query(value: &str) -> SelectionDialogEvent {
        SelectionDialogEvent {
            revision: Self::REVISION,
            occurrence: FIRST_OCCURRENCE,
            operation: SelectionDialogOperation::QueryChanged {
                mode: Self::row_mode(),
                value: value.to_owned(),
            },
        }
    }

    pub fn assert_labels(mode: &katana_ui_core::egui::text_command_surface::SearchResultMode) {
        assert_eq!(mode.options.len(), OPTION_COUNT);
        assert_eq!(mode.label, "Markdown label");
        assert_eq!(mode.options[FIRST_OPTION].label, "Case label");
        assert_eq!(mode.options[SECOND_OPTION].label, "Word label");
        assert_eq!(mode.options[THIRD_OPTION].label, "Regex label");
    }
}

const OPTION_COUNT: usize = 3;

pub struct Fixture {
    pub _directory: tempfile::TempDir,
    pub path: PathBuf,
    pub snapshot: WorkspaceSearchSnapshot,
}

impl Fixture {
    pub fn new(text: &str) -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let root = directory.path().to_path_buf();
        let path = root.join("raw-name.md");
        fs::write(&path, text)?;
        let snapshot = WorkspaceSearchSnapshot {
            root,
            tree: vec![WorkspaceSearchEntry::File(path.clone())],
        };
        Ok(Self {
            _directory: directory,
            path,
            snapshot,
        })
    }
}
