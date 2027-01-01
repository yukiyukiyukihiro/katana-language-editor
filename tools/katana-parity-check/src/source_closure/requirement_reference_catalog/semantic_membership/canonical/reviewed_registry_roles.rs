use serde::Deserialize;

use super::{NO_LOCAL_CANDIDATES, Role, RoleEntry, TypedIdentity, exact_fact, typed_target};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RegistryRole {
    requirement: String,
    row: String,
    occurrence: String,
    ordinal: usize,
    #[serde(alias = "definition")]
    identity: String,
}

const REVIEWED_DEFINITIONS: &str = include_str!("reviewed_external_definitions.json");
const REVIEWED_CONSTRUCTIONS: &str = include_str!("reviewed_external_constructions.json");

pub(super) fn definitions(facts: &[TypedIdentity]) -> Result<Vec<RoleEntry>, String> {
    entries(REVIEWED_DEFINITIONS, facts, Role::ExternalDefinition)
}

pub(super) fn constructions(facts: &[TypedIdentity]) -> Result<Vec<RoleEntry>, String> {
    entries(REVIEWED_CONSTRUCTIONS, facts, Role::DataConstruction)
}

fn entries(ledger: &str, facts: &[TypedIdentity], role: Role) -> Result<Vec<RoleEntry>, String> {
    let reviewed: Vec<RegistryRole> = serde_json::from_str(ledger)
        .map_err(|error| format!("reviewed registry role ledger is invalid: {error}"))?;
    reviewed
        .iter()
        .map(|reviewed| reviewed_entry(reviewed, facts, role))
        .collect()
}

fn reviewed_entry(
    reviewed: &RegistryRole,
    facts: &[TypedIdentity],
    role: Role,
) -> Result<RoleEntry, String> {
    let fact = exact_fact(
        facts,
        &reviewed.requirement,
        (&reviewed.row, &reviewed.occurrence),
        &reviewed.identity,
    )?;
    if fact.occurrence_ordinal != reviewed.ordinal {
        return Err(format!(
            "reviewed registry role ordinal differs: {}",
            reviewed.requirement
        ));
    }
    Ok(RoleEntry {
        row_identity: reviewed.row.clone(),
        requirement_id: reviewed.requirement.clone(),
        occurrence_identity: reviewed.occurrence.clone(),
        ordinal: reviewed.ordinal,
        ordered_candidate_set_sha256: NO_LOCAL_CANDIDATES.into(),
        expected_candidates: Vec::new(),
        targets: vec![typed_target(role, fact, &reviewed.identity)],
    })
}
