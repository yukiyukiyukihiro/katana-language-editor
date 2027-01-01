use super::super::{super::model::Catalog, retention::Baseline};
use super::{
    admission_witness::CaptureWitnessEvidence, carry_forward::CarryForwardObligation,
    projection::MemberView, role_contract::CheckerRoleContract, typed_facts::TypedFacts,
    workspace_admission::CoreAdmission,
};
use crate::source_closure::root_model::ManifestRoot;
use serde::{Deserialize, Serialize};

pub(super) const SCHEMA: &str = "kle.requirement-semantic-membership-canonical.v1";
pub(super) const RULE: &str = "kle.semantic-membership.stage-b.v1";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(in crate::source_closure) enum CanonicalMembershipEvidence {
    Captured {
        catalog: Box<CanonicalMembershipCatalog>,
    },
    NotCaptured {
        reason: String,
    },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct CanonicalMembershipCatalog {
    pub(super) schema: String,
    pub(super) membership_rule_revision: String,
    pub(super) diagnostic_only: bool,
    pub(super) execution_performed: bool,
    pub(super) passing_claimed: bool,
    pub(super) root: ManifestRoot,
    pub(super) root_sha256: String,
    pub(super) source_closure_sha256: String,
    pub(super) source_anchor_sha256: String,
    pub(super) branch_scope_sha256: String,
    pub(super) branch_catalog_sha256: String,
    pub(super) requirements_sha256: String,
    pub(super) alias_ledger_sha256: String,
    pub(super) fixed_revision: String,
    pub(super) references: Catalog,
    pub(super) reference_catalog_sha256: String,
    pub(super) cargo_lock_sha256: String,
    pub(super) retained_baseline: Baseline,
    pub(super) workspace_admissions: WorkspaceAdmissions,
    pub(super) role_contract: CheckerRoleContract,
    pub(super) role_contract_sha256: String,
    pub(super) typed_facts: TypedFacts,
    pub(super) membership_view: MemberView,
    pub(super) carry_forward_obligations: Vec<CarryForwardObligation>,
    pub(super) open_obligations: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct WorkspaceAdmissions {
    pub(super) capture_witness: CaptureWitnessEvidence,
    pub(super) core_records: Vec<CoreAdmission>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) external_sources: Option<super::external_facts::ExternalSourceWitness>,
}
