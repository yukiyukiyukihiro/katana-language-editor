use super::super::super::model::Candidate;
use super::identity;
use crate::source_closure::{
    fingerprint::sha256_hex,
    operational_input::FIXED_KATANA_REVISION,
    source_requirement_alias_ledger::{ALIAS_LEDGER, REQUIREMENTS},
};
use serde::{Deserialize, Serialize};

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
        entries: Vec::new(),
    }
}

pub(super) fn verify(contract: &CheckerRoleContract) -> Result<(), String> {
    /* WHY: 実SDKのidentityが親レビューで採用されるまでは空契約を閉じたまま保つ。 */
    identity::same(
        "checker-owned closed-empty role contract",
        &checker_owned(),
        contract,
    )
}
