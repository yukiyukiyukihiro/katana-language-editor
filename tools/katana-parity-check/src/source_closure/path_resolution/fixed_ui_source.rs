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
) -> Result<(PathBuf, String), String> {
    let file = SourcePathIdentity::new(root, &crate_src.join(file))?;
    let path = file.path();
    let bytes = std::fs::read(path).map_err(|error| format!("read {}: {error}", path.display()))?;
    if sha256_hex(&bytes) != sha {
        return Err(format!("fixed source digest mismatch: {}", path.display()));
    }
    let source =
        String::from_utf8(bytes).map_err(|error| format!("decode {}: {error}", path.display()))?;
    Ok((path.to_path_buf(), source))
}
