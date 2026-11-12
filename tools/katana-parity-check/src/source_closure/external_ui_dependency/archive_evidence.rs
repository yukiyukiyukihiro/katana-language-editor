use std::path::Path;

use super::{PACKAGE, lock::parse_named_lock, resolve_named_locked_source, source};

pub(in crate::source_closure) const ARCHIVE_EVIDENCE_PATH: &str =
    "provenance/external-ui/egui.crate";
const EPAINT_PACKAGE: &str = "epaint";
pub(in crate::source_closure) const EPAINT_ARCHIVE_EVIDENCE_PATH: &str =
    "provenance/external-ui/epaint.crate";

pub(in crate::source_closure) fn is_archive_evidence_path(path: &str) -> bool {
    path.strip_prefix("evidence/").unwrap_or(path) == ARCHIVE_EVIDENCE_PATH
}

pub(in crate::source_closure) fn is_epaint_archive_evidence_path(path: &str) -> bool {
    path.strip_prefix("evidence/").unwrap_or(path) == EPAINT_ARCHIVE_EVIDENCE_PATH
}

pub(in crate::source_closure) fn capture_locked_archive(
    katana_root: &Path,
    lock: &[u8],
) -> Result<Vec<u8>, String> {
    capture_named_locked_archive(katana_root, lock, PACKAGE)
}

pub(in crate::source_closure) fn capture_locked_epaint_archive(
    katana_root: &Path,
    lock: &[u8],
) -> Result<Vec<u8>, String> {
    capture_named_locked_archive(katana_root, lock, EPAINT_PACKAGE)
}

fn capture_named_locked_archive(
    katana_root: &Path,
    lock: &[u8],
    name: &str,
) -> Result<Vec<u8>, String> {
    let mut unresolved = Vec::new();
    let (package, locations) =
        resolve_named_locked_source(katana_root, lock, name, &mut unresolved);
    match locations {
        Some(locations) if unresolved.is_empty() => {
            source::read_named_verified_bytes(&locations.archive, name, &package)
        }
        _ => Err(format!(
            "cannot capture fixed {name} archive: {}",
            unresolved.join("; ")
        )),
    }
}

pub(in crate::source_closure) fn verify_archive_evidence_digest(
    lock: &[u8],
    digest: &str,
) -> Result<(), String> {
    verify_named_archive_digest(lock, PACKAGE, digest)
}

pub(in crate::source_closure) fn verify_epaint_archive_evidence_digest(
    lock: &[u8],
    digest: &str,
) -> Result<(), String> {
    verify_named_archive_digest(lock, EPAINT_PACKAGE, digest)
}

fn verify_named_archive_digest(lock: &[u8], name: &str, digest: &str) -> Result<(), String> {
    let mut unresolved = Vec::new();
    let package = parse_named_lock(lock, name, &mut unresolved);
    if !unresolved.is_empty() {
        return Err(format!(
            "cannot authenticate captured {name} archive: {}",
            unresolved.join("; ")
        ));
    }
    let package = package.ok_or_else(|| format!("missing {name} package in fixed Cargo.lock"))?;
    if digest.strip_prefix("sha256:") != Some(package.checksum.as_str()) {
        return Err(format!(
            "captured {name} archive differs from fixed Cargo.lock checksum"
        ));
    }
    Ok(())
}
