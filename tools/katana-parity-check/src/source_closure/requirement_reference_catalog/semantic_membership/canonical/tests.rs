#![cfg(test)]

#[path = "tests/admission.rs"]
pub(in crate::source_closure) mod admission;
#[path = "tests/admission_capture.rs"]
pub(in crate::source_closure) mod admission_capture;
#[path = "tests/embedded.rs"]
mod embedded;
#[path = "tests/fixture_support.rs"]
mod fixture_support;
#[path = "tests/identity.rs"]
mod identity;
#[path = "tests/inspection.rs"]
mod inspection;
#[path = "tests/model.rs"]
mod model;
#[path = "tests/projection.rs"]
mod projection;
#[path = "tests/publication.rs"]
mod publication;
#[path = "tests/reference_edges.rs"]
mod reference_edges;
#[path = "tests/reference_fixture.rs"]
mod reference_fixture;
#[path = "tests/reference_queue.rs"]
mod reference_queue;
#[path = "tests/retention_transition.rs"]
mod retention_transition;
#[path = "tests/role_contract.rs"]
mod role_contract;
#[path = "tests/source_reference.rs"]
mod source_reference;
#[path = "tests/validation_context.rs"]
mod validation_context;

use super::*;
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    branch_catalog::BranchScopeEvidence,
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    fixed_reference::{SdkSourceRoot, fixed_reference_root},
    profile_model::ProfileRecord,
    requirement_reference_catalog::tests::sdk_fixture,
    scan_state::ScanState,
    source_anchor_binding::SourceAnchorEvidence,
};
pub(in crate::source_closure) use fixture_support::OpenFixture;

fn captured(
    evidence: &CanonicalMembershipEvidence,
) -> Result<&super::model::CanonicalMembershipCatalog, String> {
    match evidence {
        CanonicalMembershipEvidence::Captured { catalog } => Ok(catalog),
        _ => Err("capture missing".into()),
    }
}
