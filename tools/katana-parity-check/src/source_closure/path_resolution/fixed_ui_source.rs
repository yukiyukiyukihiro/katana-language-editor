use std::path::{Path, PathBuf};

use super::identity::SourcePathIdentity;
use crate::source_closure::fingerprint::sha256_hex;

pub(super) const UI_SOURCE: &str = "crates/katana-ui/src";

pub(super) fn is_ui_source(root: &Path, crate_src: &Path) -> bool {
    crate_src == root.join(UI_SOURCE)
        || root
            .canonicalize()
            .is_ok_and(|canonical| crate_src == canonical.join(UI_SOURCE))
}

pub(super) fn fixed_source(
    root: &Path,
    crate_src: &Path,
    file: &str,
    sha: &str,
) -> Option<(PathBuf, String)> {
    let file = SourcePathIdentity::new(root, &crate_src.join(file)).ok()?;
    let bytes = std::fs::read(file.path()).ok()?;
    if sha256_hex(&bytes) != sha {
        return None;
    }
    Some((file.path().to_path_buf(), String::from_utf8(bytes).ok()?))
}
