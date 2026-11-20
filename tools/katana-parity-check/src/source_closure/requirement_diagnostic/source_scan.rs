use super::checkout::{checked_path, read_and_verify, verify_fixed_blob};
use crate::source_closure::{
    scan_state::ScanState,
    source_scan_queue::{self, QueueAuthority, QueueCapture},
};
use std::path::{Path, PathBuf};

pub(super) struct DiagnosticAuthority<'a>(pub(super) &'a Path);

impl QueueAuthority for DiagnosticAuthority<'_> {
    fn root(&self) -> &Path {
        self.0
    }
    fn checked(&self, path: &Path) -> Result<PathBuf, String> {
        checked_path(self.0, path)
    }
    fn read(&self, relative: &str) -> Result<Vec<u8>, String> {
        read_and_verify(self.0, relative)
    }
    fn verify(&self, relative: &str, sha: &str) -> Result<(), String> {
        verify_fixed_blob(self.0, relative, Some(sha))
    }
    fn missing_child(
        &self,
        path: &Path,
        error: String,
        state: &mut ScanState,
    ) -> Result<(), String> {
        let relative = crate::source_closure::path_resolution::relative_path(self.0, path);
        state.mark_target_unresolved(&relative, &std::io::Error::other(error));
        Ok(())
    }
}

pub(super) fn capture(root: &Path, paths: Vec<String>) -> Result<QueueCapture, String> {
    source_scan_queue::run(
        &DiagnosticAuthority(root),
        paths.iter().map(|path| root.join(path)).collect(),
    )
}
