use super::{LeafManifestArtifact, temp_dir};
use crate::source_closure::artifact_model::RequirementOrigin;
use crate::source_closure::branch_catalog::materialize_branch_catalog;
use crate::source_closure::canonical_leaf_binding::CanonicalLeafBindingEvidence;
use crate::source_closure::requirement_source_inventory::RequirementSourceInventoryReport;
use crate::source_closure::source_action_binding::{SourceActionBindingReport, tests::fixture};
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport;
use std::path::PathBuf;

pub(super) fn manifest() -> Result<(LeafManifestArtifact, PathBuf), String> {
    manifest_for("leaf-a", &["macos-latest", "windows-latest"])
}

fn partial_binding(
    facts: &fixture::FixtureFacts,
    branches: &crate::source_closure::artifact_model::BranchCatalogArtifact,
) -> Result<CanonicalLeafBindingEvidence, String> {
    let t3 = SourceActionBindingReport::build(&facts.state, &facts.source, &facts.requirements)?;
    let structured =
        StructuredLeafCandidatesReport::build(&facts.source, branches, &facts.requirements, &t3)?;
    Ok(CanonicalLeafBindingEvidence {
        reference_closure: crate::source_closure::source_reference_closure::ReferenceClosureCapture::NotCaptured { reason: "explicit projection-only fixture".into() },
        semantic_memberships: crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::CanonicalMembershipEvidence::NotCaptured {
            reason: "explicit unit fixture; no semantic capture".into(),
        },
        source_analysis_revision: crate::source_closure::canonical_leaf_binding::SOURCE_ANALYSIS_REVISION.into(),
        inventory: RequirementSourceInventoryReport {
            requirements_sha256: "fixture".into(), rows: vec![], entries: vec![],
        },
        t2: facts.requirements.clone(), t3, structured,
        branch_scopes: crate::source_closure::branch_catalog::BranchScopeEvidence::NotCaptured {
            reason: "partial consumer fixture has no branch-scope capture".into(),
        },
        source_anchors: crate::source_closure::source_anchor_binding::SourceAnchorEvidence::NotCaptured {
            reason: "partial fixture".into(),
        },
    })
}

pub(super) fn manifest_for(
    leaf_id: &str,
    profiles: &[&str],
) -> Result<(LeafManifestArtifact, PathBuf), String> {
    let facts = fixture::actual_fixture().map_err(|error| error.to_string())?;
    let branches =
        materialize_branch_catalog(facts.root.clone(), &facts.state, &[], facts._fixture.path())?;
    let binding = partial_binding(&facts, &branches)?;
    let mut leafs = binding.project_leafs(&branches)?;
    let leaf = leafs.first_mut().ok_or("fixture leaf is missing")?;
    leaf.leaf_id = leaf_id.into();
    leaf.required_profile_ids = profiles.iter().map(|profile| (*profile).into()).collect();
    leaf.requirement_origin = RequirementOrigin {
        kind: "test".into(),
        span: "test:1".into(),
    };
    leafs.truncate(1);
    let root = temp_dir("records-manifest")?;
    Ok((
        LeafManifestArtifact {
            root: facts.root,
            canonical_binding: binding,
            leafs,
        },
        root,
    ))
}
