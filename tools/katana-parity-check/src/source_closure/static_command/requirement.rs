use super::{model::RequirementRef, pins, source::digest};
use crate::source_closure::{
    fingerprint::sha256_hex,
    requirement_binding::RequirementBindingResult,
    requirement_reference_catalog::{model::Span, rows},
    source_requirement_alias_ledger::REQUIREMENTS,
};

const REQUIREMENT: &str = "shortcut.command-inventory-family";
const OCCURRENCE: &str =
    "crates/katana-ui/src/state/command_inventory/file_commands.rs:FileCommands::get";

pub(super) fn derive(
    document: &[u8],
    t2: &RequirementBindingResult,
) -> Result<RequirementRef, String> {
    if document != REQUIREMENTS.as_bytes() {
        return Err("requirements bytes differ from checker-owned catalog".into());
    }
    let requirements_sha256 = sha256_hex(document);
    let (row_identity, occurrence_bytes) = row_occurrence(&requirements_sha256)?;
    let raw_t2_reference = raw_reference(t2)?;
    let reference_identity = digest(&(
        "kle.static-command-requirement-reference.v1",
        &row_identity,
        OCCURRENCE,
        &occurrence_bytes,
        &raw_t2_reference,
    ))?;
    Ok(RequirementRef {
        requirements_sha256,
        row_identity,
        reference_identity,
        occurrence_bytes,
        raw_t2_reference,
    })
}

fn row_occurrence(requirements_sha256: &str) -> Result<(String, Span), String> {
    let row = super::ast::only(
        rows::collect(REQUIREMENTS)?
            .into_iter()
            .filter(|row| row.requirement_id == REQUIREMENT)
            .collect(),
        REQUIREMENT,
    )?;
    let reference = super::ast::only(
        row.occurrences
            .into_iter()
            .filter(|item| item.content == OCCURRENCE)
            .collect(),
        OCCURRENCE,
    )?;
    let row_identity = digest(&(
        "kle.static-command-requirement-row.v1",
        requirements_sha256,
        &row.requirement_id,
        &row.row_span,
        &row.raw_row,
    ))?;
    Ok((row_identity, reference.document_content_span))
}

fn raw_reference(
    t2: &RequirementBindingResult,
) -> Result<crate::source_closure::requirement_binding::RequirementBindingUnresolved, String> {
    let reference = super::ast::only(
        t2.unresolved
            .iter()
            .filter(|row| {
                row.requirement_id == REQUIREMENT && row.source_path == pins::FILE_COMMANDS
            })
            .cloned()
            .collect(),
        "raw T2 FileCommands reference",
    )?;
    if reference.short_reference != pins::FILE_COMMANDS
        || reference.reason != "no branch found in source file"
        || t2
            .bindings
            .iter()
            .any(|row| row.requirement_id == REQUIREMENT && row.source_path == pins::FILE_COMMANDS)
    {
        return Err("raw T2 FileCommands reference differs".into());
    }
    Ok(reference)
}
