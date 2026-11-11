use serde::Deserialize;

use super::{NO_LOCAL_CANDIDATES, Role, RoleEntry, TypedIdentity, exact_fact, typed_target};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DefinitionRole {
    requirement: String,
    row: String,
    occurrence: String,
    ordinal: usize,
    definition: String,
}

const REVIEWED_DEFINITIONS: &str = include_str!("reviewed_external_definitions.json");

pub(super) fn entries(definitions: &[TypedIdentity]) -> Result<Vec<RoleEntry>, String> {
    let reviewed: Vec<DefinitionRole> = serde_json::from_str(REVIEWED_DEFINITIONS)
        .map_err(|error| format!("reviewed external definition ledger is invalid: {error}"))?;
    reviewed
        .iter()
        .map(|reviewed| definition_entry(reviewed, definitions))
        .collect()
}

fn definition_entry(
    reviewed: &DefinitionRole,
    definitions: &[TypedIdentity],
) -> Result<RoleEntry, String> {
    let definition = exact_fact(
        definitions,
        &reviewed.requirement,
        (&reviewed.row, &reviewed.occurrence),
        &reviewed.definition,
    )?;
    if definition.occurrence_ordinal != reviewed.ordinal {
        return Err(format!(
            "reviewed external definition ordinal differs: {}",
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
        targets: vec![typed_target(
            Role::ExternalDefinition,
            definition,
            &reviewed.definition,
        )],
    })
}
