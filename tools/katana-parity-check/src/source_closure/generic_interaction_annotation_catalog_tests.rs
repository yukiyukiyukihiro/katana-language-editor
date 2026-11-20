use super::super::branch_catalog::materialize_branch_catalog;
use super::super::canonical_leaf_binding::SOURCE_ANALYSIS_REVISION;
use super::super::requirement_binding::RequirementBindingResult;
use super::super::requirement_source_inventory::RequirementSourceInventoryReport;
use super::super::source_action_binding::SourceActionBindingReport;
use super::super::source_action_binding::tests::fixture;
use super::super::structured_leaf_candidates::StructuredLeafCandidatesReport;
use super::*;

fn fixture_branches(facts: &fixture::FixtureFacts) -> Result<BranchCatalogArtifact, String> {
    let mut branches =
        materialize_branch_catalog(facts.root.clone(), &facts.state, &[], facts._fixture.path())?;
    for branch in &mut branches.branches {
        branch.active_profile_ids = vec![
            "macos-latest".into(),
            "windows-latest".into(),
            "ubuntu-latest".into(),
        ];
    }
    Ok(branches)
}

fn fixture_inputs() -> Result<(CanonicalLeafBindingEvidence, BranchCatalogArtifact), String> {
    let facts = fixture::actual_fixture().map_err(|error| error.to_string())?;
    let branches = fixture_branches(&facts)?;
    let t3 = SourceActionBindingReport::build(&facts.state, &facts.source, &facts.requirements)?;
    let structured =
        StructuredLeafCandidatesReport::build(&facts.source, &branches, &facts.requirements, &t3)?;
    let evidence = fixture_evidence(facts.requirements, t3, structured);
    Ok((evidence, branches))
}

fn fixture_evidence(
    t2: RequirementBindingResult,
    t3: SourceActionBindingReport,
    structured: StructuredLeafCandidatesReport,
) -> CanonicalLeafBindingEvidence {
    CanonicalLeafBindingEvidence {
        reference_closure: crate::source_closure::source_reference_closure::ReferenceClosureCapture::NotCaptured { reason: "explicit projection-only fixture".into() },
        semantic_memberships: crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::CanonicalMembershipEvidence::NotCaptured {
            reason: "explicit unit fixture; no semantic capture".into(),
        },
        source_analysis_revision: SOURCE_ANALYSIS_REVISION.into(),
        inventory: RequirementSourceInventoryReport {
            requirements_sha256: "fixture".into(),
            rows: vec![],
            entries: vec![],
        },
        t2,
        t3,
        structured,
        branch_scopes: crate::source_closure::branch_catalog::BranchScopeEvidence::NotCaptured {
            reason: "partial annotation fixture has no branch-scope capture".into(),
        },
        source_anchors: super::super::source_anchor_binding::SourceAnchorEvidence::NotCaptured {
            reason: "partial fixture".into(),
        },
    }
}

#[test]
fn catalog_covers_every_candidate_with_immutable_evidence() -> Result<(), String> {
    let (evidence, branches) = fixture_inputs()?;
    let catalog = evidence.annotation_catalog(&branches)?;
    let output = serde_json::to_value(&catalog).map_err(|error| error.to_string())?;
    let entries = output["entries"]
        .as_array()
        .ok_or_else(|| "catalog entries must be an array".to_string())?;

    assert_eq!(output["schema"], SCHEMA);
    assert_eq!(entries.len(), evidence.structured.candidates.len());
    assert!(entries.iter().all(|entry| {
        entry["source_candidate_fingerprint"]
            .as_str()
            .is_some_and(|value| value.starts_with("sha256:"))
            && entry["source_sha256"]
                .as_str()
                .is_some_and(|value| !value.is_empty())
            && entry["branch_excerpt_sha256"]
                .as_str()
                .is_some_and(|value| !value.is_empty())
    }));
    Ok(())
}
