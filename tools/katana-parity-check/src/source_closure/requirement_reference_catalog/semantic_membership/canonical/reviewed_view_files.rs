use serde::Serialize;

use super::{RoleEntry, identity};
use crate::source_closure::{
    fingerprint::sha256_hex,
    requirement_reference_catalog::{
        model::{Candidate, Catalog, FileIdentity, RequirementRow, SelectionOutcome},
        semantic_membership::model::Role,
    },
};

use super::super::projection::Target;

#[path = "reviewed_view_file_pins.rs"]
mod pins;

struct ViewSourcePin {
    requirement: &'static str,
    row_sha256: &'static str,
    ordinals: &'static [usize],
    reference_sha256: &'static str,
}

#[derive(Serialize)]
struct FileReference<'a> {
    ordinal: usize,
    occurrence_sha256: String,
    files: Vec<&'a FileIdentity>,
}

pub(super) fn entries(references: &Catalog) -> Result<Vec<RoleEntry>, String> {
    let mut entries = Vec::new();
    for pin in pins::REVIEWED {
        if let Some(row) = references
            .rows
            .iter()
            .find(|row| row.requirement_id == pin.requirement)
        {
            entries.extend(reviewed_row(row, pin)?);
        }
    }
    Ok(entries)
}

fn reviewed_row(row: &RequirementRow, pin: &ViewSourcePin) -> Result<Vec<RoleEntry>, String> {
    let collected = pin
        .ordinals
        .iter()
        .map(|ordinal| reference(row, *ordinal))
        .collect::<Result<Vec<_>, _>>()?;
    let Some(references) = collected.into_iter().collect::<Option<Vec<_>>>() else {
        return Ok(Vec::new());
    };
    if sha256_hex(row.raw_row.as_bytes()) != pin.row_sha256
        || identity::digest("kle.stage-b.reviewed-view-files.v1", &references)?
            != pin.reference_sha256
    {
        return Err(format!(
            "reviewed view source references differ for {}",
            pin.requirement
        ));
    }
    let row_identity = identity::digest("kle.stage-b.row-full-identity.v1", row)?;
    let candidate_set = identity::digest(
        "kle.stage-b.ordered-candidates.v1",
        &Vec::<Candidate>::new(),
    )?;
    Ok(references
        .into_iter()
        .map(|reference| role_entry(pin, reference, &row_identity, &candidate_set))
        .collect())
}

fn reference(row: &RequirementRow, ordinal: usize) -> Result<Option<FileReference<'_>>, String> {
    let occurrence = row
        .occurrences
        .get(ordinal)
        .ok_or("reviewed view source reference is missing")?;
    if !matches!(
        occurrence.selection,
        SelectionOutcome::FileOnly | SelectionOutcome::FileSet
    ) {
        return Ok(None);
    }
    let files = occurrence.authenticated_files().collect::<Vec<_>>();
    if occurrence.ordinal != ordinal || files.is_empty() || !occurrence.candidates.is_empty() {
        return Err("reviewed view source reference has inconsistent file identity".into());
    }
    Ok(Some(FileReference {
        ordinal,
        occurrence_sha256: identity::digest("kle.stage-b.occurrence-full-identity.v1", occurrence)?,
        files,
    }))
}

fn role_entry(
    pin: &ViewSourcePin,
    reference: FileReference<'_>,
    row_identity: &str,
    candidate_set: &str,
) -> RoleEntry {
    RoleEntry {
        row_identity: row_identity.into(),
        requirement_id: pin.requirement.into(),
        occurrence_identity: reference.occurrence_sha256,
        ordinal: reference.ordinal,
        ordered_candidate_set_sha256: candidate_set.into(),
        expected_candidates: Vec::new(),
        targets: reference
            .files
            .into_iter()
            .map(|file| Target::File {
                role: Role::File,
                identity: file.clone(),
            })
            .collect(),
    }
}
