use super::*;
use crate::source_closure::branch_catalog::materialize_branch_catalog;
use crate::source_closure::canonical_leaf_binding::SOURCE_ANALYSIS_REVISION;
use crate::source_closure::requirement_binding::RequirementBindingResult;
use crate::source_closure::requirement_source_inventory::RequirementSourceInventoryReport;
use crate::source_closure::source_action_binding::SourceActionBindingReport;
use crate::source_closure::source_action_binding::tests::fixture;
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport;

pub(super) fn provenance() -> ConsumerPlanProvenance {
    ConsumerPlanProvenance {
        run_id: "test-run".into(),
        source_closure_sha256: format!("sha256:{}", "a".repeat(64)),
        profile_fingerprint: format!("sha256:{}", "b".repeat(64)),
    }
}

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

pub(super) fn fixture_inputs()
-> Result<(CanonicalLeafBindingEvidence, BranchCatalogArtifact), String> {
    let facts = fixture::actual_fixture().map_err(|error| error.to_string())?;
    let branches = fixture_branches(&facts)?;
    let t3 = SourceActionBindingReport::build(&facts.state, &facts.source, &facts.requirements)?;
    let structured =
        StructuredLeafCandidatesReport::build(&facts.source, &branches, &facts.requirements, &t3)?;
    Ok((
        fixture_evidence(facts.requirements, t3, structured),
        branches,
    ))
}

fn fixture_evidence(
    t2: RequirementBindingResult,
    t3: SourceActionBindingReport,
    structured: StructuredLeafCandidatesReport,
) -> CanonicalLeafBindingEvidence {
    CanonicalLeafBindingEvidence {
        reference_closure: crate::source_closure::source_reference_closure::ReferenceClosureCapture::NotCaptured { reason: "explicit projection-only fixture".into() },
        semantic_memberships: crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::CanonicalMembershipEvidence::NotCaptured { reason: "explicit unit fixture; no semantic capture".into() },
        source_analysis_revision: SOURCE_ANALYSIS_REVISION.into(),
        inventory: RequirementSourceInventoryReport { requirements_sha256: "fixture".into(), rows: vec![], entries: vec![] },
        t2, t3, structured,
        branch_scopes: crate::source_closure::branch_catalog::BranchScopeEvidence::NotCaptured { reason: "partial mapping fixture has no branch-scope capture".into() },
        source_anchors: crate::source_closure::source_anchor_binding::SourceAnchorEvidence::NotCaptured { reason: "partial fixture".into() },
    }
}

pub(super) fn mapping_for(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
) -> Result<GenericInteractionMapping, String> {
    let leafs = evidence.project_leafs(branches)?;
    let mappings = evidence
        .structured
        .candidates
        .iter()
        .map(|candidate| mapping_entry(candidate, &leafs))
        .collect::<Result<Vec<_>, String>>()?;
    Ok(GenericInteractionMapping {
        schema: SCHEMA.into(),
        mappings,
    })
}

fn mapping_entry(
    candidate: &crate::source_closure::structured_leaf_candidates::StructuredLeafCandidate,
    leafs: &[crate::source_closure::artifact_model::LeafStatusRecord],
) -> Result<GenericInteractionMappingEntry, String> {
    let leaf = leafs
        .iter()
        .find(|leaf| leaf.source_candidate_fingerprint == candidate.identity_fingerprint)
        .ok_or_else(|| "fixture candidate must have a projected leaf".to_string())?;
    Ok(GenericInteractionMappingEntry {
        source_candidate_fingerprint: leaf.source_candidate_fingerprint.clone(),
        requirement_origin_span: leaf.requirement_origin.span.clone(),
        source_branch_id: leaf.source_branches[0].clone(),
        action_origin_id: leaf.action_origin_ids[0].clone(),
        required_profile_ids: vec![
            "macos-latest".into(),
            "windows-latest".into(),
            "ubuntu-latest".into(),
        ],
        interaction: "toolbar_activation".into(),
        visible_path: vec!["editor".into(), "toolbar".into()],
        state_preconditions: vec!["editable".into()],
        kuc_component: "TextCommandSurface".into(),
        kle_public_show_signature: "EguiLanguageEditor::show".into(),
        kle_opaque_transit: "opaque-target".into(),
        declared_effect_kind: DeclaredEffectKind::InProcessHost,
        semantic_evidence: vec![semantic_evidence(candidate)],
    })
}

fn semantic_evidence(
    candidate: &crate::source_closure::structured_leaf_candidates::StructuredLeafCandidate,
) -> SemanticEvidence {
    SemanticEvidence {
        source_path: candidate.requirement_binding.source_path.clone(),
        source_sha256: candidate.requirement_binding.source_sha256.clone(),
        branch_id: candidate.requirement_binding.branch_id.clone(),
        span_start_line: candidate.requirement_binding.span_start_line,
        span_end_line: candidate.requirement_binding.span_end_line,
        source_excerpt_sha256: candidate.requirement_binding.source_excerpt_sha256.clone(),
    }
}
