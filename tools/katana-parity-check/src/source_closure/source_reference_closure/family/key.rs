use super::super::{InvalidEvidence, SourceParents};
use crate::source_closure::{
    requirement_binding::reference_roles::{PinnedRoleEvidence, ReferenceKey, ReferenceRole},
    requirement_reference_catalog::semantic_membership::canonical::{
        ReferenceCatalogView, ReferenceSubject,
    },
};

pub(super) const REQUIREMENT: &str = "shortcut.command-inventory-family";
pub(super) const PATH: &str = "crates/katana-ui/src/state/command_inventory/file_commands.rs";
const SELECTOR: &str =
    "crates/katana-ui/src/state/command_inventory/file_commands.rs:FileCommands::get";
const SHA: &str = "sha256:2cde3748ffd1e2228fd4ee45e914a010e795d7ceab1781fdb60b0643e5c6ed18";

pub(in crate::source_closure::source_reference_closure) fn matches(key: &ReferenceKey) -> bool {
    key.requirement_id == REQUIREMENT && key.source_path == PATH && key.short_reference == PATH
}

pub(super) fn verify(parents: &SourceParents<'_>) -> Result<(), InvalidEvidence> {
    let rows = parents
        .t2
        .unresolved
        .iter()
        .filter(|row| row.requirement_id == REQUIREMENT && row.source_path == PATH)
        .collect::<Vec<_>>();
    let [row] = rows.as_slice() else {
        return Err("missing or duplicate FileCommands T2 origin"
            .to_string()
            .into());
    };
    if row.short_reference != PATH
        || row.reason != "no branch found in source file"
        || parents
            .t2
            .bindings
            .iter()
            .any(|row| row.requirement_id == REQUIREMENT && row.source_path == PATH)
    {
        return Err("changed or branch-forged FileCommands reference"
            .to_string()
            .into());
    }
    Ok(())
}

pub(super) fn verify_edge(
    key: &ReferenceKey,
    edge: &PinnedRoleEvidence,
) -> Result<(), InvalidEvidence> {
    if !matches(key)
        || edge.role != ReferenceRole::StaticCommandFamilyOrigin
        || edge.symbol != "FileCommands::get"
        || edge.evidence_path != PATH
        || edge.file_sha != SHA
    {
        return Err(InvalidEvidence::Pin(
            "foreign static command family origin".into(),
        ));
    }
    Ok(())
}

pub(in crate::source_closure::source_reference_closure) fn subject(
    view: &ReferenceCatalogView,
) -> Result<ReferenceSubject, InvalidEvidence> {
    let matches = view
        .subjects
        .iter()
        .filter(|(id, selector, value)| {
            id == REQUIREMENT
                && selector == SELECTOR
                && value.path == PATH
                && value.file_sha256 == SHA
        })
        .collect::<Vec<_>>();
    match matches.as_slice() {
        [entry] => Ok(entry.2.clone()),
        _ => Err(InvalidEvidence::Pin(
            "missing or ambiguous exact FileCommands occurrence".into(),
        )),
    }
}

pub(in crate::source_closure::source_reference_closure) fn same_subject(
    a: &ReferenceSubject,
    b: &ReferenceSubject,
) -> bool {
    a.row_id == b.row_id
        && a.occurrence_id == b.occurrence_id
        && a.ordered_candidates_sha256 == b.ordered_candidates_sha256
        && a.path == b.path
        && a.file_sha256 == b.file_sha256
}
