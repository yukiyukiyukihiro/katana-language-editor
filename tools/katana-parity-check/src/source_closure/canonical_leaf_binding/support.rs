use serde::Serialize;

use super::super::{
    artifact_model::SourceClosureArtifact,
    requirement_source_inventory::RequirementSourceInventoryReport,
    source_requirement_alias_ledger::{REQUIREMENTS, RequirementSourceAliasLedger},
};

pub(super) fn inventory(
    source: &SourceClosureArtifact,
) -> Result<RequirementSourceInventoryReport, String> {
    let aliases = RequirementSourceAliasLedger::verified_alias_entries()?;
    RequirementSourceInventoryReport::build(REQUIREMENTS.as_bytes(), source, &aliases)
}

pub(super) fn same<T: Serialize>(name: &str, expected: &T, actual: &T) -> Result<(), String> {
    let expected = serde_json::to_vec(expected)
        .map_err(|error| format!("serialize expected {name}: {error}"))?;
    let actual =
        serde_json::to_vec(actual).map_err(|error| format!("serialize stored {name}: {error}"))?;
    if expected == actual {
        Ok(())
    } else {
        Err(format!("{name} differs from canonical reconstruction"))
    }
}
