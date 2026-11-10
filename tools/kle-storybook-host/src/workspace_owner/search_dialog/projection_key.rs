use super::{DialogMode, WorkspaceDialogLabels, WorkspaceSearchDialog};
use crate::{WorkspaceContentHit, WorkspaceContentOptions, WorkspaceSearchSnapshot};
use katana_language_editor::search::filename::FilenameOptions;
use std::{ops::Range, path::PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub(super) struct ProjectionKey {
    filename: FilenameKey,
    markdown: MarkdownKey,
    labels: WorkspaceDialogLabels,
    active: DialogMode,
    open: bool,
    root: Option<PathBuf>,
}

#[derive(Debug, PartialEq, Eq)]
struct FilenameKey {
    query: String,
    include: String,
    exclude: String,
    options: FilenameOptions,
    paths: Vec<PathBuf>,
}

#[derive(Debug, PartialEq, Eq)]
struct MarkdownKey {
    query: String,
    options: WorkspaceContentOptions,
    history: Vec<String>,
    hits: Vec<HitKey>,
}

#[derive(Debug, PartialEq, Eq)]
struct HitKey {
    path: PathBuf,
    line: usize,
    range: Range<usize>,
    snippet: String,
}

impl ProjectionKey {
    pub(super) fn capture(
        dialog: &WorkspaceSearchDialog,
        labels: &WorkspaceDialogLabels,
        workspace: Option<&WorkspaceSearchSnapshot>,
        open: bool,
    ) -> Self {
        Self {
            filename: FilenameKey::capture(dialog),
            markdown: MarkdownKey::capture(dialog),
            labels: labels.clone(),
            active: dialog.active_mode,
            open,
            root: workspace.map(|workspace| workspace.root.clone()),
        }
    }
}

impl FilenameKey {
    fn capture(dialog: &WorkspaceSearchDialog) -> Self {
        let session = &dialog.filename;
        Self {
            query: session.query().to_owned(),
            include: session.include().to_owned(),
            exclude: session.exclude().to_owned(),
            options: session.options(),
            paths: session.search().results().to_vec(),
        }
    }
}

impl MarkdownKey {
    fn capture(dialog: &WorkspaceSearchDialog) -> Self {
        let session = &dialog.markdown;
        Self {
            query: session.query().to_owned(),
            options: session.options(),
            history: session.search().history().to_vec(),
            hits: session
                .search()
                .report()
                .hits
                .iter()
                .map(HitKey::from)
                .collect(),
        }
    }
}

impl From<&WorkspaceContentHit> for HitKey {
    fn from(hit: &WorkspaceContentHit) -> Self {
        Self {
            path: hit.path.clone(),
            line: hit.line_index,
            range: hit.byte_range.clone(),
            snippet: hit.snippet.clone(),
        }
    }
}
