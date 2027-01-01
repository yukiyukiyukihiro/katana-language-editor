use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReviewedReferenceBindings {
    pub(in crate::source_closure) requirement_binding_fingerprint: String,
    pub(in crate::source_closure) structured_candidates_fingerprint: String,
    pub(in crate::source_closure) entries: Vec<ReviewedReferenceBinding>,
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct ReferenceKey {
    pub(in crate::source_closure) requirement_id: String,
    pub(in crate::source_closure) short_reference: String,
    pub(in crate::source_closure) source_path: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct ReviewedReferenceBinding {
    pub(in crate::source_closure) key: ReferenceKey,
    pub(in crate::source_closure) disposition: ReferenceDisposition,
    pub(in crate::source_closure) edges: Vec<PinnedRoleEvidence>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct PinnedRoleEvidence {
    pub(in crate::source_closure) role: ReferenceRole,
    pub(in crate::source_closure) symbol: String,
    pub(in crate::source_closure) evidence_path: String,
    pub(in crate::source_closure) file_sha: String,
    pub(in crate::source_closure) line_range: (usize, usize),
    pub(in crate::source_closure) excerpt_sha: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(in crate::source_closure) enum ReferenceRole {
    DeclarationTestSupport,
    StaticCommandFamilyOrigin,
    RouteCandidate { candidate_links: Vec<String> },
    SharedHostTransport,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(in crate::source_closure) enum ReferenceDisposition {
    Unresolved { reason: String },
    Bound { branch_ids: Vec<String> },
}
