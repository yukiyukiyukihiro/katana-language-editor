use super::{FilenameDialogProjectionError, FilenameDialogSelection};
use crate::filename_search::FilenameWorkspace;
use katana_ui_core::egui::text_command_surface::{KucDialogTarget, SearchResultRow};
use std::path::{Path, PathBuf};

pub(super) fn project(
    paths: &[PathBuf],
    revision: u64,
    workspace: Option<&FilenameWorkspace>,
) -> Result<(Vec<SearchResultRow>, FilenameDialogSelection), FilenameDialogProjectionError> {
    let mut results = Vec::with_capacity(paths.len());
    let mut selection = FilenameDialogSelection {
        revision,
        targets: Vec::with_capacity(paths.len()),
    };
    for (index, path) in paths.iter().enumerate() {
        let target = row_target(revision, index)?;
        results.push(project_row(target.clone(), path, workspace));
        selection.targets.push((target, path.clone()));
    }
    Ok((results, selection))
}

fn row_target(
    revision: u64,
    index: usize,
) -> Result<KucDialogTarget, FilenameDialogProjectionError> {
    let index = u64::try_from(index).map_err(|_| FilenameDialogProjectionError::RowOverflow)?;
    Ok(KucDialogTarget::from_opaque_bytes(
        [revision.to_be_bytes(), index.to_be_bytes()].concat(),
    ))
}

fn project_row(
    target: KucDialogTarget,
    path: &Path,
    workspace: Option<&FilenameWorkspace>,
) -> SearchResultRow {
    let relative = workspace
        .and_then(|workspace| path.strip_prefix(&workspace.root).ok())
        .unwrap_or(path);
    SearchResultRow {
        target,
        label: relative.display().to_string(),
        auxiliary_label: None,
        snippet: None,
        highlights: Vec::new(),
        disabled: false,
    }
}
