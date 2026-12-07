use super::{CoreFilenameQuery, FilenameEntry, FilenameWorkspace};
use std::borrow::Cow;
use std::path::{Path, PathBuf};

pub(super) fn matches(workspace: &FilenameWorkspace, plan: &CoreFilenameQuery) -> Vec<PathBuf> {
    let mut results = Vec::new();
    visit(&workspace.tree, &workspace.root, plan, &mut results);
    results
}

fn visit(
    tree: &[FilenameEntry],
    root: &Path,
    plan: &CoreFilenameQuery,
    results: &mut Vec<PathBuf>,
) {
    for entry in tree {
        match entry {
            FilenameEntry::File(path) => {
                let name = path
                    .file_name()
                    .map_or(Cow::Borrowed(""), |name| name.to_string_lossy());
                let relative = path.strip_prefix(root).unwrap_or(path).to_string_lossy();
                if plan.is_match(&name, &relative) {
                    results.push(path.clone());
                }
            }
            FilenameEntry::Directory { children, .. } => visit(children, root, plan, results),
        }
    }
}
