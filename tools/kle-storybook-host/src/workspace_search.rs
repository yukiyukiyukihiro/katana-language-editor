use std::path::PathBuf;

mod scan;
#[cfg(test)]
mod scan_tests;

pub use scan::{WorkspaceScanOptions, WorkspaceSearchScanner};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceSearchEntry {
    File(PathBuf),
    Directory {
        path: PathBuf,
        children: Vec<WorkspaceSearchEntry>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceSearchSnapshot {
    pub root: PathBuf,
    pub tree: Vec<WorkspaceSearchEntry>,
}

impl WorkspaceSearchSnapshot {
    pub(super) fn candidate_files(&self) -> Vec<PathBuf> {
        let mut files = Vec::new();
        WorkspaceSearchEntry::collect_files(&self.tree, &mut files);
        files
    }
}

impl WorkspaceSearchEntry {
    fn collect_files(tree: &[Self], files: &mut Vec<PathBuf>) {
        for entry in tree {
            match entry {
                Self::File(path) => files.push(path.clone()),
                Self::Directory { children, .. } => Self::collect_files(children, files),
            }
        }
    }

    pub fn markdown_descendants(&self) -> Option<Vec<PathBuf>> {
        let Self::Directory { children, .. } = self else {
            return None;
        };

        let mut files = Vec::new();
        Self::collect_files(children, &mut files);
        files.retain(|path| crate::workspace_content::is_markdown(path));
        Some(files)
    }

    pub fn directory_path(&self) -> Option<&std::path::Path> {
        let Self::Directory { path, .. } = self else {
            return None;
        };
        Some(path)
    }
}

#[cfg(test)]
mod tests;
