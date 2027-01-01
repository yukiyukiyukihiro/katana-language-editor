use super::TestResult;
use std::path::{Path, PathBuf};

type DiskEntries = Vec<(PathBuf, Option<Vec<u8>>)>;

pub(super) struct Disk {
    entries: DiskEntries,
}

impl Disk {
    pub(super) fn capture(root: &Path) -> TestResult<Self> {
        let mut entries = Vec::new();
        Self::collect(root, &mut entries)?;
        entries.sort_by(|left, right| left.0.cmp(&right.0));
        Ok(Self { entries })
    }

    fn collect(root: &Path, entries: &mut DiskEntries) -> TestResult {
        for entry in std::fs::read_dir(root)? {
            let path = entry?.path();
            if path.is_dir() {
                entries.push((path.clone(), None));
                Self::collect(&path, entries)?;
            } else {
                let bytes = std::fs::read(&path)?;
                entries.push((path, Some(bytes)));
            }
        }
        Ok(())
    }

    pub(super) fn unchanged(&self, root: &Path) -> TestResult {
        assert_eq!(Self::capture(root)?.entries, self.entries);
        Ok(())
    }
}
