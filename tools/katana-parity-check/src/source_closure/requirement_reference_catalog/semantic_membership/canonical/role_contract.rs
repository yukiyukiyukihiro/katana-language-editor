use super::super::super::model::Candidate;
use super::{identity, typed_facts::TypedFacts};
use crate::source_closure::{
    fingerprint::sha256_hex,
    operational_input::FIXED_KATANA_REVISION,
    source_requirement_alias_ledger::{ALIAS_LEDGER, REQUIREMENTS},
};
use serde::{Deserialize, Serialize};

#[path = "reviewed_external_roles.rs"]
mod reviewed_external_roles;

#[path = "reviewed_file_roles.rs"]
mod reviewed_file_roles;

#[path = "reviewed_local_symbols.rs"]
mod reviewed_local_symbols;

#[path = "reviewed_file_references.rs"]
mod reviewed_file_references;

#[path = "reviewed_trait_pairs.rs"]
mod reviewed_trait_pairs;

#[cfg(test)]
#[path = "role_contract/file_population_tests.rs"]
pub(super) mod file_population_tests;

use super::super::super::model::Catalog;

#[cfg(test)]
pub(super) fn reviewed_source_paths() -> impl Iterator<Item = &'static str> {
    reviewed_file_roles::source_paths()
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CheckerRoleContract {
    pub(super) schema: String,
    pub(super) rule_revision: String,
    pub(super) fixed_revision: String,
    pub(super) requirements_sha256: String,
    pub(super) alias_ledger_sha256: String,
    pub(super) entries: Vec<RoleEntry>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RoleEntry {
    pub(super) row_identity: String,
    pub(super) requirement_id: String,
    pub(super) occurrence_identity: String,
    pub(super) ordinal: usize,
    pub(super) ordered_candidate_set_sha256: String,
    pub(super) expected_candidates: Vec<Candidate>,
    pub(super) targets: Vec<super::projection::Target>,
}

pub(super) fn checker_owned() -> CheckerRoleContract {
    CheckerRoleContract {
        schema: "kle.semantic-role-contract.stage-b.v1".into(),
        rule_revision: super::model::RULE.into(),
        fixed_revision: FIXED_KATANA_REVISION.into(),
        requirements_sha256: sha256_hex(REQUIREMENTS.as_bytes()),
        alias_ledger_sha256: sha256_hex(ALIAS_LEDGER.as_bytes()),
        entries: reviewed_file_roles::entries(),
    }
}

pub(super) fn checker_owned_with_facts(
    typed: &TypedFacts,
    references: &Catalog,
) -> Result<CheckerRoleContract, String> {
    let mut contract = checker_owned();
    contract
        .entries
        .extend(reviewed_external_roles::entries(typed)?);
    contract
        .entries
        .extend(super::search_routes::reviewed_entries(
            &typed.search_routes,
        )?);
    contract
        .entries
        .extend(reviewed_local_symbols::entries(references)?);
    contract
        .entries
        .extend(reviewed_file_references::entries(references)?);
    contract
        .entries
        .extend(reviewed_trait_pairs::entries(references)?);
    Ok(contract)
}

pub(super) fn verify_with_facts(
    contract: &CheckerRoleContract,
    typed: &TypedFacts,
    references: &Catalog,
) -> Result<(), String> {
    identity::same(
        "checker-owned reviewed role contract",
        &checker_owned_with_facts(typed, references)?,
        contract,
    )
}

#[cfg(test)]
pub(super) fn verify(contract: &CheckerRoleContract) -> Result<(), String> {
    /* WHY: 入力成果物が自分で選んだ参照を承認済みとして扱えないようにする。 */
    identity::same(
        "checker-owned reviewed role contract",
        &checker_owned(),
        contract,
    )
}
