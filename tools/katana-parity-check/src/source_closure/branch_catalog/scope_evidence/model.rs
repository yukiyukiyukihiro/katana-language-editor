use serde::{Deserialize, Serialize};

use crate::source_closure::{edge_model::ClosureEdge, root_model::ManifestRoot};

pub(super) const SCHEMA: &str = "kle.branch-scope-catalog.v1";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ScopeCatalog {
    pub(super) schema: String,
    pub(super) source_closure_sha256: String,
    pub(super) root: ManifestRoot,
    pub(super) files: Vec<ScopeFile>,
    pub(super) branches: Vec<ScopedBranch>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ScopeFile {
    pub(super) path: String,
    pub(super) sha256: String,
    pub(super) source_utf8: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ScopedBranch {
    pub(super) branch_id: String,
    pub(super) edge: ClosureEdge,
}
