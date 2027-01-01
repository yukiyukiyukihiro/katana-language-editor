use crate::text_document_registry::tests::TestResult;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Tree {
    root: PathBuf,
    entries: BTreeMap<PathBuf, Option<Vec<u8>>>,
}

impl Tree {
    pub(super) fn capture(root: &Path) -> TestResult<Self> {
        let mut entries = BTreeMap::new();
        collect(root, root, &mut entries)?;
        Ok(Self {
            root: root.to_owned(),
            entries,
        })
    }

    pub(super) fn unchanged(&self) -> TestResult {
        assert_eq!(Self::capture(&self.root)?, *self);
        Ok(())
    }
}

fn collect(
    root: &Path,
    directory: &Path,
    entries: &mut BTreeMap<PathBuf, Option<Vec<u8>>>,
) -> TestResult {
    entries.insert(directory.strip_prefix(root)?.to_owned(), None);
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            collect(root, &path, entries)?;
        } else if kind.is_file() {
            entries.insert(path.strip_prefix(root)?.to_owned(), Some(fs::read(&path)?));
        } else {
            return Err("fixture contains an unsupported filesystem entry".into());
        }
    }
    Ok(())
}
