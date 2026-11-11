use serde::{Deserialize, Serialize};

use super::super::model::{Catalog, FileIdentity};

pub(super) const SCHEMA: &str = "kle.requirement-semantic-membership-diagnostic.v1";
pub(super) const RULE: &str = "kle.semantic-membership.stage-a.v1";

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Diagnostic {
    pub(super) schema: String,
    pub(super) membership_rule_revision: String,
    pub(super) diagnostic_only: bool,
    pub(super) execution_performed: bool,
    pub(super) passing_claimed: bool,
    pub(super) reference_catalog_sha256: String,
    pub(super) references: Catalog,
    pub(super) checker_ledger: super::ledger::Ledger,
    pub(super) checker_ledger_sha256: String,
    pub(super) registry: super::input::RegistryObservation,
    pub(super) retained_baseline: super::retention::Baseline,
    pub(super) supplemental_sources: Vec<super::supplemental::Observation>,
    pub(super) memberships: Vec<RequirementMemberships>,
    pub(super) open_obligations: Vec<OpenObligation>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RequirementMemberships {
    pub(super) requirement_id: String,
    pub(super) row_identity_sha256: String,
    pub(super) occurrences: Vec<OccurrenceMemberships>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OccurrenceMemberships {
    pub(super) ordinal: usize,
    pub(super) occurrence_identity_sha256: String,
    pub(super) ordered_candidate_set_sha256: String,
    pub(super) candidate_identity_sha256: Vec<String>,
    pub(super) targets: Vec<Membership>,
    pub(super) open_obligations: Vec<OpenObligation>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Membership {
    pub(super) role: Role,
    pub(super) basis: Basis,
    pub(super) target: Target,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Basis {
    AuthenticatedFileSourceOnly,
    UniqueSyntacticSourceOnly,
    #[serde(rename = "authenticated_line_range_source_only")]
    AuthenticatedLineRange,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "kind", deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum Target {
    File {
        identity: FileIdentity,
    },
    LineRange {
        identity: super::super::model::FileLineRangeIdentity,
    },
    Local {
        candidate_index: usize,
        identity_sha256: String,
    },
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) enum Role {
    #[serde(rename = "file_membership")]
    File,
    #[serde(rename = "search_action_route_membership")]
    SearchActionRoute,
    #[serde(rename = "source_line_range_membership")]
    SourceLineRange,
    #[serde(rename = "signature_membership")]
    Signature,
    #[serde(rename = "implementation_membership")]
    Implementation,
    #[serde(rename = "free_function_membership")]
    FreeFunction,
    #[serde(rename = "enum_variant_membership")]
    EnumVariant,
    #[serde(rename = "data_construction_membership")]
    DataConstruction,
    #[serde(rename = "struct_declaration_membership")]
    StructDeclaration,
    #[serde(rename = "test_declaration_membership")]
    TestDeclaration,
    #[serde(rename = "external_definition_membership")]
    ExternalDefinition,
    #[serde(rename = "external_invocation_membership")]
    ExternalInvocation,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum OpenObligation {
    AmbiguousReference,
    UnsupportedOrMissingReference,
    ReviewedSelectionAbsent,
    TypedAnchorIdentityNotCaptured,
    TypedExternalIdentityNotCaptured,
    TypedEnumConstructionTestIdentityNotCaptured,
    CanonicalAdmissionOutsideClosure,
    BehaviorAndExecutionNotProven,
    InheritedUnresolvedRetained,
}
