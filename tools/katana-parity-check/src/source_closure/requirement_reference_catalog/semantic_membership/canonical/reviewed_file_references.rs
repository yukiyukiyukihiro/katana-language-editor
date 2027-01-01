use serde::{Deserialize, Serialize};

use super::{RoleEntry, identity};
use crate::source_closure::{
    fingerprint::sha256_hex,
    requirement_reference_catalog::{
        model::{Candidate, Catalog, FileIdentity, RequirementRow, SelectionOutcome},
        semantic_membership::model::Role,
    },
};

use super::super::projection::Target;

const REVIEWED_REFERENCES: &str = include_str!("reviewed_file_references.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileScopePin {
    requirement: String,
    row_sha256: String,
    references: Vec<ReferencePin>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReferencePin {
    ordinal: usize,
    reference_sha256: String,
}

#[derive(Serialize)]
struct FileReference<'a> {
    ordinal: usize,
    occurrence_sha256: String,
    files: Vec<&'a FileIdentity>,
}

pub(super) fn entries(references: &Catalog) -> Result<Vec<RoleEntry>, String> {
    let pins: Vec<FileScopePin> = serde_json::from_str(REVIEWED_REFERENCES)
        .map_err(|error| format!("reviewed file reference ledger is invalid: {error}"))?;
    let candidate_set = identity::digest(
        "kle.stage-b.ordered-candidates.v1",
        &Vec::<Candidate>::new(),
    )?;
    let mut entries = Vec::new();
    for pin in &pins {
        if let Some(row) = references
            .rows
            .iter()
            .find(|row| row.requirement_id == pin.requirement)
        {
            entries.extend(reviewed_row(row, pin, &candidate_set)?);
        }
    }
    Ok(entries)
}

fn reviewed_row(
    row: &RequirementRow,
    pin: &FileScopePin,
    candidate_set: &str,
) -> Result<Vec<RoleEntry>, String> {
    if sha256_hex(row.raw_row.as_bytes()) != pin.row_sha256 {
        return Err(format!(
            "reviewed file requirement source differs for {}",
            pin.requirement
        ));
    }
    let row_identity = identity::digest("kle.stage-b.row-full-identity.v1", row)?;
    let mut entries = Vec::new();
    for expected in &pin.references {
        if let Some(reference) = reference(row, expected.ordinal)? {
            let actual = identity::digest("kle.stage-b.reviewed-file-reference.v1", &reference)?;
            if actual != expected.reference_sha256 {
                return Err(format!(
                    "reviewed file reference differs for {} occurrence {}",
                    pin.requirement, expected.ordinal
                ));
            }
            entries.push(role_entry(pin, reference, &row_identity, candidate_set));
        }
    }
    Ok(entries)
}

fn reference(row: &RequirementRow, ordinal: usize) -> Result<Option<FileReference<'_>>, String> {
    let occurrence = row
        .occurrences
        .get(ordinal)
        .ok_or("reviewed file reference is missing")?;
    if !matches!(
        occurrence.selection,
        SelectionOutcome::FileOnly | SelectionOutcome::FileSet
    ) {
        return Ok(None);
    }
    let files = occurrence.authenticated_files().collect::<Vec<_>>();
    if occurrence.ordinal != ordinal || files.is_empty() || !occurrence.candidates.is_empty() {
        return Err("reviewed file reference has inconsistent file identity".into());
    }
    Ok(Some(FileReference {
        ordinal,
        occurrence_sha256: identity::digest("kle.stage-b.occurrence-full-identity.v1", occurrence)?,
        files,
    }))
}

fn role_entry(
    pin: &FileScopePin,
    reference: FileReference<'_>,
    row_identity: &str,
    candidate_set: &str,
) -> RoleEntry {
    RoleEntry {
        row_identity: row_identity.into(),
        requirement_id: pin.requirement.clone(),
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
