use super::temp_dir;
use crate::source_closure::artifact_model::{LeafManifestArtifact, RequirementOrigin};
use crate::source_closure::branch_catalog::BranchScopeEvidence;
use crate::source_closure::branch_catalog::materialize_branch_catalog;
use crate::source_closure::canonical_leaf_binding::CanonicalLeafBindingEvidence;
use crate::source_closure::requirement_source_inventory::RequirementSourceInventoryReport;
use crate::source_closure::source_action_binding::SourceActionBindingReport;
use crate::source_closure::source_action_binding::tests::fixture;
use crate::source_closure::source_anchor_binding::SourceAnchorEvidence;
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport;
use std::path::PathBuf;

pub(in crate::source_closure) fn manifest() -> Result<(LeafManifestArtifact, PathBuf), String> {
    let facts = fixture::actual_fixture().map_err(|error| error.to_string())?;
    let branches =
        materialize_branch_catalog(facts.root.clone(), &facts.state, &[], facts._fixture.path())?;
    let t3 = SourceActionBindingReport::build(&facts.state, &facts.source, &facts.requirements)?;
    let structured =
        StructuredLeafCandidatesReport::build(&facts.source, &branches, &facts.requirements, &t3)?;
    let binding = fixture_binding(facts.requirements, t3, structured);
    let leafs = fixture_leafs(&binding, &branches)?;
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

fn fixture_binding(
    t2: crate::source_closure::requirement_binding::RequirementBindingResult,
    t3: SourceActionBindingReport,
    structured: StructuredLeafCandidatesReport,
) -> CanonicalLeafBindingEvidence {
    CanonicalLeafBindingEvidence {
        branch_scopes: BranchScopeEvidence::not_captured("partial fixture"),
        source_anchors: SourceAnchorEvidence::not_captured("partial fixture"),
        source_analysis_revision:
            crate::source_closure::canonical_leaf_binding::SOURCE_ANALYSIS_REVISION.into(),
        inventory: RequirementSourceInventoryReport {
            requirements_sha256: "fixture".into(),
            rows: vec![],
            entries: vec![],
        },
        t2,
        t3,
        structured,
    }
}

fn fixture_leafs(
    binding: &CanonicalLeafBindingEvidence,
    branches: &crate::source_closure::artifact_model::BranchCatalogArtifact,
) -> Result<Vec<crate::source_closure::artifact_model::LeafStatusRecord>, String> {
    let mut leafs = binding.project_leafs(branches)?;
    let leaf = leafs.first_mut().ok_or("fixture leaf is missing")?;
    leaf.leaf_id = "leaf-a".into();
    leaf.required_profile_ids = vec!["macos-latest".into(), "windows-latest".into()];
    leaf.requirement_origin = RequirementOrigin {
        kind: "test".into(),
        span: "test:1".into(),
    };
    leafs.truncate(1);
    Ok(leafs)
}
