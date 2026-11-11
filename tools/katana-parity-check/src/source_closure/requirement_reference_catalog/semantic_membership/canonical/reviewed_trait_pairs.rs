use serde::Deserialize;

use super::{RoleEntry, identity};
use crate::source_closure::{
    fingerprint::sha256_hex,
    requirement_reference_catalog::{
        model::{Candidate, Catalog, Occurrence, RequirementRow, SelectionOutcome},
        semantic_membership::{identity::role, model::Role},
    },
};

use super::super::projection::Target;

const REVIEWED_PAIRS: &str = include_str!("reviewed_trait_pairs.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TraitPairPin {
    requirement: String,
    row_sha256: String,
    ordinal: usize,
    occurrence_sha256: String,
    candidate_set_sha256: String,
    candidate_sha256: [String; 2],
}

pub(super) fn entries(references: &Catalog) -> Result<Vec<RoleEntry>, String> {
    let pins: Vec<TraitPairPin> = serde_json::from_str(REVIEWED_PAIRS)
        .map_err(|error| format!("reviewed trait pair ledger is invalid: {error}"))?;
    pins.iter()
        .filter_map(|pin| reviewed_entry(references, pin).transpose())
        .collect()
}

fn reviewed_entry(references: &Catalog, pin: &TraitPairPin) -> Result<Option<RoleEntry>, String> {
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
        .ok_or("reviewed trait pair occurrence is missing")?;
    if occurrence.selection != SelectionOutcome::MultipleCandidates {
        return Ok(None);
    }
    verify_pair(row, occurrence, pin)?;
    Ok(Some(RoleEntry {
        row_identity: identity::digest("kle.stage-b.row-full-identity.v1", row)?,
        requirement_id: pin.requirement.clone(),
        occurrence_identity: pin.occurrence_sha256.clone(),
        ordinal: pin.ordinal,
        ordered_candidate_set_sha256: pin.candidate_set_sha256.clone(),
        expected_candidates: occurrence.candidates.clone(),
        targets: targets(&occurrence.candidates, pin),
    }))
}

fn verify_pair(
    row: &RequirementRow,
    occurrence: &Occurrence,
    pin: &TraitPairPin,
) -> Result<(), String> {
    let candidates = occurrence.candidates.as_slice();
    if occurrence.ordinal == pin.ordinal
        && sha256_hex(row.raw_row.as_bytes()) == pin.row_sha256
        && identity::digest("kle.stage-b.occurrence-full-identity.v1", occurrence)?
            == pin.occurrence_sha256
        && identity::digest("kle.stage-b.ordered-candidates.v1", &occurrence.candidates)?
            == pin.candidate_set_sha256
        && candidates
            .iter()
            .map(role)
            .eq([Role::Signature, Role::Implementation])
        && pair_identity(candidates, pin)?
    {
        return Ok(());
    }
    Err(format!(
        "reviewed trait pair differs for {} occurrence {}",
        pin.requirement, pin.ordinal
    ))
}

fn pair_identity(candidates: &[Candidate], pin: &TraitPairPin) -> Result<bool, String> {
    for (candidate, expected) in candidates.iter().zip(&pin.candidate_sha256) {
        if identity::digest("kle.stage-b.local-full-identity.v1", candidate)? != *expected {
            return Ok(false);
        }
    }
    Ok(true)
}

fn targets(candidates: &[Candidate], pin: &TraitPairPin) -> Vec<Target> {
    candidates
        .iter()
        .zip(&pin.candidate_sha256)
        .enumerate()
        .map(
            |(candidate_index, (candidate, identity_sha256))| Target::Local {
                role: role(candidate),
                candidate_index,
                identity: Box::new(candidate.clone()),
                identity_sha256: identity_sha256.clone(),
            },
        )
        .collect()
}
