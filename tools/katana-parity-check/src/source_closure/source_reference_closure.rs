use super::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    branch_catalog::ValidatedScopeSourceBytes,
    requirement_binding::{RequirementBindingResult, reference_roles::ReviewedReferenceBindings},
    requirement_reference_catalog::semantic_membership::canonical as semantic,
    requirement_source_inventory::RequirementSourceInventoryReport,
    source_action_binding::SourceActionBindingReport,
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};
use serde::Serialize;

mod branch_links;
mod family;
#[cfg(test)]
mod family_tests;
mod final_bytes;
mod model;
mod parents;
mod routes;
mod solver;
#[cfg(test)]
mod tests;
mod validated;
mod validation;

pub(in crate::source_closure) use branch_links::BranchInspection;
pub(in crate::source_closure) use final_bytes::ValidatedSourceBytes;
use model::{ParentIdentity, ReferenceClosureV2};
pub(in crate::source_closure) use model::{ReferenceClosureCapture, ValidatedReferenceClosure};
pub(in crate::source_closure) use validation::{capture_sdk, validate_embedded, validate_sdk};
const SCHEMA: &str = "kle.source-reference-closure.v2";

#[derive(Debug)]
pub(in crate::source_closure) enum InvalidEvidence {
    Parent(String),
    Pin(String),
    Stored(String),
}

impl std::fmt::Display for InvalidEvidence {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (kind, message) = match self {
            Self::Parent(message) => ("parent", message),
            Self::Pin(message) => ("pin", message),
            Self::Stored(message) => ("stored", message),
        };
        write!(out, "source reference {kind}: {message}")
    }
}

impl From<String> for InvalidEvidence {
    fn from(value: String) -> Self {
        Self::Parent(value)
    }
}

pub(in crate::source_closure) struct SourceParents<'a> {
    pub(in crate::source_closure) source: &'a SourceClosureArtifact,
    pub(in crate::source_closure) source_bytes: &'a [u8],
    pub(in crate::source_closure) branches: &'a BranchCatalogArtifact,
    pub(in crate::source_closure) scopes:
        &'a crate::source_closure::branch_catalog::BranchScopeEvidence,
    pub(in crate::source_closure) scope_view:
        &'a crate::source_closure::branch_catalog::ValidatedScopeView<'a, 'a>,
    pub(in crate::source_closure) inventory: &'a RequirementSourceInventoryReport,
    pub(in crate::source_closure) t2: &'a RequirementBindingResult,
    pub(in crate::source_closure) t3: &'a SourceActionBindingReport,
    pub(in crate::source_closure) structured: &'a StructuredLeafCandidatesReport,
    pub(in crate::source_closure) semantic: &'a semantic::CanonicalMembershipEvidence,
    pub(in crate::source_closure) sources: &'a [ValidatedScopeSourceBytes<'a>],
}

fn assemble(
    p: &SourceParents<'_>,
    family: &family::ValidatedFamily,
    origin: model::ValidationOrigin,
) -> Result<ValidatedReferenceClosure, InvalidEvidence> {
    parents::verify(p)?;
    let view = semantic::reference_catalog_view(p.semantic)?;
    let roles = ReviewedReferenceBindings::derive(p.t2, p.structured, p.sources)
        .map_err(InvalidEvidence::Pin)?;
    let value = ReferenceClosureV2 {
        schema: SCHEMA.into(),
        parents: identity(p, &view)?,
        records: solver::solve(p, &roles, &view, family)?,
    };
    family::stored(&value)?;
    let branch_links = branch_links::derive(p, family, &view)?;
    Ok(ValidatedReferenceClosure {
        value,
        branch_links,
        binding_identity: None,
        origin,
    })
}

fn identity(
    p: &SourceParents<'_>,
    view: &semantic::ReferenceCatalogView,
) -> Result<ParentIdentity, InvalidEvidence> {
    Ok(ParentIdentity {
        revision: p.source.root.katana_revision.clone(),
        source_sha256: super::fingerprint::sha256_hex(p.source_bytes),
        branches_sha256: super::fingerprint::sha256_hex(&canonical_bytes(p.branches)?),
        t2_fingerprint: p.t2.fingerprint.clone(),
        t3_fingerprint: p.t3.fingerprint.clone(),
        structured_fingerprint: p.structured.fingerprint.clone(),
        semantic_reference_sha256: view.identity.clone(),
    })
}

pub(super) fn hash(value: &impl Serialize) -> Result<String, InvalidEvidence> {
    let bytes = serde_json::to_vec(value).map_err(|e| InvalidEvidence::Parent(e.to_string()))?;
    Ok(super::fingerprint::sha256_hex(&bytes))
}

pub(in crate::source_closure) fn canonical_bytes(
    value: &impl Serialize,
) -> Result<Vec<u8>, InvalidEvidence> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    Ok(bytes)
}
