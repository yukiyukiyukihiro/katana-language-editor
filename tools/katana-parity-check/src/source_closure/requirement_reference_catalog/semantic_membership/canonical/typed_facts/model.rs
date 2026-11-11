use crate::source_closure::source_anchor::typed_context::TypedAnchor;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(in crate::source_closure) enum FactEvidence<T> {
    Captured { facts: Vec<T> },
    NotCaptured { reason: String },
}
impl<T> FactEvidence<T> {
    pub(in crate::source_closure) fn captured(facts: Vec<T>) -> Self {
        Self::Captured { facts }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct TypedIdentity {
    pub(in crate::source_closure) origin: String,
    pub(in crate::source_closure) fixed_revision: String,
    pub(in crate::source_closure) path: String,
    pub(in crate::source_closure) file_sha256: String,
    pub(in crate::source_closure) row_identity: String,
    pub(in crate::source_closure) occurrence_identity: String,
    pub(in crate::source_closure) occurrence_ordinal: usize,
    pub(in crate::source_closure) anchor: TypedAnchor,
}
