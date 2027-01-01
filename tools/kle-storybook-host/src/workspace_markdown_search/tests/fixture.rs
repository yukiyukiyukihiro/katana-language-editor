use super::{Snapshot, TestResult};
use crate::WorkspaceSearchEntry as Entry;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) struct Fixture<'a> {
    root: &'a Path,
}

impl<'a> Fixture<'a> {
    pub(super) fn new(root: &'a Path) -> Self {
        Self { root }
    }

    pub(super) fn root(&self) -> &Path {
        self.root
    }

    pub(super) fn write(&self, relative: &str, bytes: &[u8]) -> TestResult<PathBuf> {
        let path = self.root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, bytes)?;
        Ok(path)
    }

    pub(super) fn snapshot(&self, relative: &[&str]) -> Snapshot {
        Snapshot {
            root: self.root.to_path_buf(),
            tree: relative
                .iter()
                .map(|name| Entry::File(self.root.join(name)))
                .collect(),
        }
    }
}
