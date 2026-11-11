use super::{RoleEntry, identity};
use crate::source_closure::fingerprint::sha256_hex;
use crate::source_closure::requirement_reference_catalog::{
    model::{Candidate, Catalog, Occurrence, RequirementRow, SelectionOutcome},
    semantic_membership::identity::role as candidate_role,
};

use super::super::projection::Target;

struct SymbolRole {
    requirement: &'static str,
    row_source_sha256: &'static str,
    ordinal: usize,
    occurrence: &'static str,
    candidates: &'static str,
    candidate: &'static str,
}

#[path = "reviewed_local_symbols/editor.rs"]
mod editor;
#[path = "reviewed_local_symbols/search.rs"]
mod search;

pub(super) fn entries(references: &Catalog) -> Result<Vec<RoleEntry>, String> {
    search::REVIEWED
        .iter()
        .chain(editor::REVIEWED)
        .filter_map(|pin| entry(references, pin).transpose())
        .collect()
}

fn entry(references: &Catalog, pin: &SymbolRole) -> Result<Option<RoleEntry>, String> {
    let Some(row) = references
        .rows
        .iter()
        .find(|row| row.requirement_id == pin.requirement)
    else {
        return Ok(None);
    };
    let occurrence = row
        .occurrences
        .get(pin.ordinal)
        .ok_or("reviewed local source symbol has no reference occurrence")?;
    if occurrence.selection != SelectionOutcome::UniqueSyntacticCandidate {
        return Ok(None);
    }
    let [candidate] = occurrence.candidates.as_slice() else {
        return Err("reviewed local source symbol must have one source candidate".into());
    };
    verify_pin(row, occurrence, pin)?;
    let row_identity = identity::digest("kle.stage-b.row-full-identity.v1", row)?;
    Ok(Some(role_entry(pin, candidate, row_identity)))
}

fn role_entry(pin: &SymbolRole, candidate: &Candidate, row_identity: String) -> RoleEntry {
    RoleEntry {
        row_identity,
        requirement_id: pin.requirement.into(),
        occurrence_identity: pin.occurrence.into(),
        ordinal: pin.ordinal,
        ordered_candidate_set_sha256: pin.candidates.into(),
        expected_candidates: vec![candidate.clone()],
        targets: vec![Target::Local {
            role: candidate_role(candidate),
            candidate_index: 0,
            identity: Box::new(candidate.clone()),
            identity_sha256: pin.candidate.into(),
        }],
    }
}

fn verify_pin(
    row: &RequirementRow,
    occurrence: &Occurrence,
    pin: &SymbolRole,
) -> Result<(), String> {
    let actual = [
        sha256_hex(row.raw_row.as_bytes()),
        identity::digest("kle.stage-b.occurrence-full-identity.v1", occurrence)?,
        identity::digest("kle.stage-b.ordered-candidates.v1", &occurrence.candidates)?,
        identity::digest(
            "kle.stage-b.local-full-identity.v1",
            &occurrence.candidates[0],
        )?,
    ];
    if occurrence.ordinal == pin.ordinal
        && actual
            == [
                pin.row_source_sha256,
                pin.occurrence,
                pin.candidates,
                pin.candidate,
            ]
    {
        Ok(())
    } else {
        Err(format!(
            "reviewed local source symbol differs at {} occurrence {}",
            pin.requirement, pin.ordinal
        ))
    }
}
