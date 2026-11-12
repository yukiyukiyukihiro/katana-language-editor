use std::path::Path;

use super::{
    PACKAGE,
    lock::{LockPackage, parse_named_lock},
    resolve_named_locked_source, source,
};
use crate::source_closure::fingerprint::sha256_hex;
use crate::source_closure::operational_input::EvidenceRef;

pub(in crate::source_closure) const ARCHIVE_EVIDENCE_PATH: &str =
    "provenance/external-ui/egui.crate";
const EPAINT_PACKAGE: &str = "epaint";
pub(in crate::source_closure) const EPAINT_ARCHIVE_EVIDENCE_PATH: &str =
    "provenance/external-ui/epaint.crate";
pub(in crate::source_closure) const EPAINT_CURSOR_EVIDENCE_PATH: &str =
    "provenance/external-ui/epaint-cursor-source.json";

pub(in crate::source_closure) fn is_archive_evidence_path(path: &str) -> bool {
    path.strip_prefix("evidence/").unwrap_or(path) == ARCHIVE_EVIDENCE_PATH
}

fn is_epaint_archive_evidence_path(path: &str) -> bool {
    path.strip_prefix("evidence/").unwrap_or(path) == EPAINT_ARCHIVE_EVIDENCE_PATH
}

fn is_epaint_cursor_evidence_path(path: &str) -> bool {
    path.strip_prefix("evidence/").unwrap_or(path) == EPAINT_CURSOR_EVIDENCE_PATH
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

pub(in crate::source_closure) fn capture_epaint_cursor_proof(
    lock: &[u8],
    archive: &[u8],
) -> Result<Vec<u8>, String> {
    verify_fixed_epaint_witness(lock, &sha256_hex(archive))?;
    source::epaint_cursor::capture(archive, &named_locked_package(lock, EPAINT_PACKAGE)?)
}

pub(in crate::source_closure) fn verified_epaint_cursor_spans(
    lock: &[u8],
    evidence: &[EvidenceRef],
) -> Result<Vec<source::CursorSourceSpan>, String> {
    let archive = evidence
        .iter()
        .find(|entry| is_epaint_archive_evidence_path(&entry.path));
    if let Some(entry) = archive {
        verify_epaint_archive_evidence_digest(lock, &entry.sha256)?;
    }
    let Some(proof) = evidence
        .iter()
        .find(|entry| is_epaint_cursor_evidence_path(&entry.path))
    else {
        return Ok(Vec::new());
    };
    let archive = archive.ok_or("fixed epaint cursor proof has no registry archive evidence")?;
    verify_epaint_cursor_proof(lock, &archive.sha256, &proof.sha256)?;
    Ok(source::epaint_cursor::reviewed_spans())
}

fn verify_epaint_cursor_proof(
    lock: &[u8],
    archive_digest: &str,
    proof_digest: &str,
) -> Result<(), String> {
    verify_fixed_epaint_witness(lock, archive_digest)?;
    if sha256_hex(&source::epaint_cursor::proof_bytes()?) != proof_digest {
        return Err("fixed epaint cursor source proof differs from authenticated spans".into());
    }
    Ok(())
}

fn verify_fixed_epaint_witness(lock: &[u8], archive_digest: &str) -> Result<(), String> {
    if sha256_hex(lock) != source::FIXED_EGUI_LOCK_SHA256
        || archive_digest != source::epaint_cursor::FIXED_ARCHIVE_SHA256
    {
        return Err("epaint cursor source differs from the fixed registry witness".into());
    }
    Ok(())
}

fn verify_named_archive_digest(lock: &[u8], name: &str, digest: &str) -> Result<(), String> {
    let package = named_locked_package(lock, name)?;
    if digest.strip_prefix("sha256:") != Some(package.checksum.as_str()) {
        return Err(format!(
            "captured {name} archive differs from fixed Cargo.lock checksum"
        ));
    }
    Ok(())
}

fn named_locked_package(lock: &[u8], name: &str) -> Result<LockPackage, String> {
    let mut unresolved = Vec::new();
    let package = parse_named_lock(lock, name, &mut unresolved);
    if !unresolved.is_empty() {
        return Err(format!(
            "cannot authenticate captured {name} archive: {}",
            unresolved.join("; ")
        ));
    }
    package.ok_or_else(|| format!("missing {name} package in fixed Cargo.lock"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_epaint_source_spans_require_the_archive_evidence_record() -> Result<(), String> {
        let proof = EvidenceRef {
            capture_id: "local-fixed-epaint-proof".into(),
            path: EPAINT_CURSOR_EVIDENCE_PATH.into(),
            sha256: sha256_hex(&source::epaint_cursor::proof_bytes()?),
            command_or_source: "fixed epaint source spans".into(),
            runner_label: "read-only-local-source".into(),
            exit_status: 0,
        };
        let error = verified_epaint_cursor_spans(b"", &[proof])
            .err()
            .ok_or("epaint source proof accepted without its archive record")?;
        assert_eq!(
            error,
            "fixed epaint cursor proof has no registry archive evidence"
        );
        Ok(())
    }
}
