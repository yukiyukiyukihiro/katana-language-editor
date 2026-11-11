use std::path::Path;

use super::authority::PinnedGitSourceAuthority;

pub(in crate::source_closure) struct SdkSourceRoot {
    authority: PinnedGitSourceAuthority,
}

impl SdkSourceRoot {
    pub(in crate::source_closure) fn open(root: &Path) -> Result<Self, String> {
        Ok(Self {
            authority: PinnedGitSourceAuthority::production(root)?,
        })
    }

    pub(in crate::source_closure) fn open_default() -> Result<Self, String> {
        let root = std::env::var_os("KATANA_REPO")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(super::KATANA_REFERENCE_REPOSITORY));
        Self::open(&root)
    }

    pub(in crate::source_closure) fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        self.authority.read_path(path)
    }

    pub(in crate::source_closure) fn directory_paths(
        &self,
        path: &str,
    ) -> Result<Vec<String>, String> {
        self.authority.directory_paths(path)
    }
}
