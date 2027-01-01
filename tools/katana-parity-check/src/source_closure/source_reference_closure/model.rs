use super::family::StoredFamily;
use crate::source_closure::{
    requirement_binding::reference_roles::{PinnedRoleEvidence, ReferenceKey},
    requirement_reference_catalog::semantic_membership::canonical::ReferenceSubject,
    source_action_binding::SourceActionRouteCandidate,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(in crate::source_closure) enum ReferenceClosureCapture {
    Captured(Box<ReferenceClosureV2>),
    NotCaptured { reason: String },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct ReferenceClosureV2 {
    pub(super) schema: String,
    pub(super) parents: ParentIdentity,
    pub(super) records: Vec<ReferenceResolution>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ParentIdentity {
    pub(super) revision: String,
    pub(super) source_sha256: String,
    pub(super) branches_sha256: String,
    pub(super) t2_fingerprint: String,
    pub(super) t3_fingerprint: String,
    pub(super) structured_fingerprint: String,
    pub(super) semantic_reference_sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ReferenceResolution {
    pub(super) key: ReferenceKey,
    pub(super) raw_reason: String,
    pub(super) subjects: Vec<ContributingSubject>,
    pub(super) edges: Vec<PinnedRoleEvidence>,
    pub(super) disposition: SourceDisposition,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ContributingSubject {
    pub(super) identity: ReferenceSubject,
    pub(super) relation: SubjectRelation,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum SubjectRelation {
    FileProvenanceContext,
    ExactRouteOrigin,
    ExactStaticCommandOrigin,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum SourceDisposition {
    ProvenanceVerified {
        primary_edge_sha256: String,
    },
    RoutesVerified {
        routes: Vec<RouteProof>,
    },
    StaticCommandFamilyVerified {
        family: Box<StoredFamily>,
        subject: ReferenceSubject,
    },
    Open {
        reason: OpenReferenceReason,
    },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum OpenReferenceReason {
    UnreviewedReference,
    NoProvenStructuredRoute,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct RouteProof {
    pub(in crate::source_closure) route_id: String,
    pub(in crate::source_closure) branch_id: String,
    pub(in crate::source_closure) candidate_fingerprint: String,
    pub(in crate::source_closure) route: SourceActionRouteCandidate,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum ValidationOrigin {
    Embedded,
    ProvidedSdk,
}

pub(in crate::source_closure) struct ValidatedReferenceClosure {
    pub(super) branch_links: super::branch_links::BranchRelations,
    pub(super) value: ReferenceClosureV2,
    pub(super) binding_identity: Option<String>,
    pub(super) origin: ValidationOrigin,
}
