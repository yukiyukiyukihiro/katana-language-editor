use std::collections::BTreeMap;

use super::{
    lock::{LockPackage, parse_lock},
    source,
};
use crate::source_closure::source_anchor::typed_context::TypedAnchor;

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

pub(super) fn authenticated_package(lock: &[u8]) -> Result<LockPackage, String> {
    let mut errors = Vec::new();
    parse_lock(lock, &mut errors)
        .filter(|_| errors.is_empty())
        .ok_or_else(|| errors.join("; "))
}
