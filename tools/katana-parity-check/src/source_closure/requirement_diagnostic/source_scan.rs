use super::checkout::{VerifiedCheckout, checked_path};
use crate::source_closure::{
    scan_state::ScanState,
    source_scan_queue::{self, QueueAuthority, QueueCapture},
};
use std::path::{Path, PathBuf};

impl QueueAuthority for VerifiedCheckout<'_> {
    fn root(&self) -> &Path {
        self.checkout_root()
    }
    fn checked(&self, path: &Path) -> Result<PathBuf, String> {
        checked_path(self.checkout_root(), path)
    }
    fn read(&self, relative: &str) -> Result<Vec<u8>, String> {
        self.read_checked(relative)
    }
    fn verify(&self, relative: &str, sha: &str) -> Result<(), String> {
        self.verify_digest(relative, sha)
    }
    fn missing_child(
        &self,
        path: &Path,
        error: String,
        state: &mut ScanState,
    ) -> Result<(), String> {
        let relative =
            crate::source_closure::path_resolution::relative_path(self.checkout_root(), path);
        state.mark_target_unresolved(&relative, &std::io::Error::other(error));
        Ok(())
    }
}

pub(super) fn capture(root: &Path, paths: Vec<String>) -> Result<QueueCapture, String> {
    source_scan_queue::run(
        &VerifiedCheckout::open(root)?,
        paths.iter().map(|path| root.join(path)).collect(),
    )
}
