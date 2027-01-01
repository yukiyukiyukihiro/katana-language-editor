use std::collections::BTreeMap;

use serde::Serialize;

use super::super::{
    requirement_binding::RequirementBindingUnresolved, requirement_reference_catalog::model::Span,
    source_action_binding::SourceActionRouteCandidate,
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum SourceError {
    InvalidSource(String),
    AmbiguousRoute(String),
    PopulationMismatch(String),
    ForeignParent(String),
}

impl std::fmt::Display for SourceError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "{self:?}")
    }
}

#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct SourceSaveDraftV1 {
    pub(super) schema: DraftSchema,
    pub(super) use_only: DraftUse,
    pub(super) execution: Execution,
    pub(super) profile_authentication: ProfileAuthentication,
    pub(super) canonical_candidate: CanonicalUse,
    pub(super) parents: SourceParents,
    pub(super) population: FileCommandPopulationV1,
    pub(super) registration_identity: String,
    pub(super) source_route_identity: String,
    pub(super) raw_t3_route: RawT3RouteRef,
    pub(super) selection: SelectionProgramProof,
    pub(super) route: SaveRouteProof,
}

#[derive(Debug, Serialize)]
pub(super) enum DraftSchema {
    #[serde(rename = "kle.static-command-source-draft.v1")]
    V1,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum DraftUse {
    DiagnosticOnly,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Execution {
    NotExecuted,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ProfileAuthentication {
    NotAuthenticated,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum CanonicalUse {
    Ineligible,
}

#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SourceParents {
    pub(super) fixed_revision: &'static str,
    pub(super) raw_t2_fingerprint: String,
    pub(super) raw_t3_fingerprint: String,
    pub(super) structured_fingerprint: String,
    pub(super) structured_identity_set_sha256: String,
    pub(super) fixed_files: BTreeMap<&'static str, String>,
}

#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RequirementRef {
    pub(super) requirements_sha256: String,
    pub(super) row_identity: String,
    pub(super) reference_identity: String,
    pub(super) occurrence_bytes: Span,
    pub(super) raw_t2_reference: RequirementBindingUnresolved,
}

#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FileCommandPopulationV1 {
    pub(super) requirement: RequirementRef,
    pub(super) file_registrations: Vec<OrderedRegistration>,
    pub(super) raw_zero_reference_routes: Vec<RawT3RouteRef>,
    pub(super) raw_zero_reference_set_sha256: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawT3RouteRef {
    pub(super) registration_id: String,
    pub(super) parent_fingerprint: String,
    pub(super) route_identity: String,
    pub(super) route: SourceActionRouteCandidate,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FixedAstSite {
    pub(super) span_domain: &'static str,
    pub(super) path: String,
    pub(super) file_sha256: String,
    pub(super) resolved_owner: &'static str,
    pub(super) node_kind: &'static str,
    pub(super) bytes: Span,
    pub(super) start_line: usize,
    pub(super) start_column: usize,
    pub(super) end_line: usize,
    pub(super) end_column: usize,
    pub(super) excerpt_sha256: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OrderedRegistration {
    pub(super) id: String,
    pub(super) producer_index: usize,
    pub(super) inventory_index: usize,
    pub(super) construction_item: FixedAstSite,
    pub(super) fields: BTreeMap<String, FixedAstSite>,
}

#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct InventoryProducer {
    pub(super) extension: FixedAstSite,
    pub(super) registrations: Vec<OrderedRegistration>,
}

#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SelectionProgramProof {
    pub(super) winner: ConditionalWinner,
    pub(super) binding_policy: BindingPolicy,
    pub(super) order_policy: OrderPolicy,
    pub(super) inventory: Vec<InventoryProducer>,
    pub(super) sites: BTreeMap<&'static str, Vec<FixedAstSite>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum BindingPolicy {
    CurrentOsOverrideReplacesDefaults,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum OrderPolicy {
    DescendingMaxEffectivePlusSeparatedPartsThenInventoryOrder,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ConditionalWinner {
    RequiresAll([SelectionCondition; SELECTION_CONDITION_COUNT]),
}

pub(super) const SELECTION_CONDITION_COUNT: usize = 7;

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum SelectionCondition {
    NotRecording,
    ContextAllowsGlobal,
    ActiveDocument,
    EffectiveBindingParses,
    NotReservedByEditor,
    ConsumedBeforeAnyOtherCommandWins,
    PendingNotOverwrittenBeforeTake,
}

#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SaveRouteProof {
    pub(super) definition: FixedAstSite,
    pub(super) construction: FixedAstSite,
    pub(super) dispatch: FixedAstSite,
    pub(super) dispatch_pattern: FixedAstSite,
    pub(super) handler: FixedAstSite,
    pub(super) ordered_statements: BTreeMap<&'static str, Vec<FixedAstSite>>,
    pub(super) owner_resolution: Vec<FixedAstSite>,
}
