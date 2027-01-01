use std::collections::BTreeMap;

use super::{
    lock::{LockPackage, parse_lock},
    source,
};
use crate::source_closure::{fingerprint::sha256_hex, source_anchor::typed_context::TypedAnchor};

pub(in crate::source_closure) struct RegistrySyntaxFact {
    pub(in crate::source_closure) path: String,
    pub(in crate::source_closure) file_sha256: String,
    pub(in crate::source_closure) anchor: TypedAnchor,
}

pub(in crate::source_closure) fn captured_definitions(
    lock: &[u8],
    archive: &[u8],
) -> Result<BTreeMap<String, RegistrySyntaxFact>, String> {
    source::collect(archive, &authenticated_package(lock)?)
}

pub(in crate::source_closure) fn captured_tab_filter_construction(
    lock: &[u8],
    archive: &[u8],
) -> Result<Option<RegistrySyntaxFact>, String> {
    source::capture_tab_filter(archive, &authenticated_package(lock)?)
}

pub(in crate::source_closure) fn captured_cursor_entry(
    lock: &[u8],
    archive: &[u8],
) -> Result<Vec<source::CursorSourceSpan>, String> {
    if !is_fixed_egui_witness(lock, archive) {
        return Ok(Vec::new());
    }
    source::capture_cursor_entry(archive, &authenticated_package(lock)?)
}

pub(in crate::source_closure) fn captured_editor_input_entries(
    lock: &[u8],
    archive: &[u8],
) -> Result<source::EditorInputRegistryProof, String> {
    if !is_fixed_egui_witness(lock, archive) {
        return Err("editor input source differs from the fixed egui registry witness".into());
    }
    source::capture_editor_input_entries(archive, &authenticated_package(lock)?)
}

fn is_fixed_egui_witness(lock: &[u8], archive: &[u8]) -> bool {
    sha256_hex(lock) == source::FIXED_EGUI_LOCK_SHA256
        && sha256_hex(archive) == source::FIXED_EGUI_ARCHIVE_SHA256
}

pub(super) fn authenticated_package(lock: &[u8]) -> Result<LockPackage, String> {
    let mut errors = Vec::new();
    parse_lock(lock, &mut errors)
        .filter(|_| errors.is_empty())
        .ok_or_else(|| errors.join("; "))
}
