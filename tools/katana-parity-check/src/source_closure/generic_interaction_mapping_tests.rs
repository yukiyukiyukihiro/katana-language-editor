use super::super::branch_catalog::materialize_branch_catalog;
use super::super::canonical_leaf_binding::SOURCE_ANALYSIS_REVISION;
use super::super::requirement_binding::RequirementBindingResult;
use super::super::requirement_source_inventory::RequirementSourceInventoryReport;
use super::super::source_action_binding::SourceActionBindingReport;
use super::super::source_action_binding::tests::fixture;
use super::super::structured_leaf_candidates::StructuredLeafCandidatesReport;
use super::*;

fn provenance() -> ConsumerPlanProvenance {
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
            reason: "partial mapping fixture has no branch-scope capture".into(),
        },
        source_anchors: super::super::source_anchor_binding::SourceAnchorEvidence::NotCaptured {
            reason: "partial fixture".into(),
        },
    }
}

fn mapping_for(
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
    candidate: &super::super::structured_leaf_candidates::StructuredLeafCandidate,
    leafs: &[super::super::artifact_model::LeafStatusRecord],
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
    candidate: &super::super::structured_leaf_candidates::StructuredLeafCandidate,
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

#[test]
fn enriches_only_a_total_identity_matched_mapping() -> Result<(), String> {
    let (evidence, branches) = fixture_inputs()?;
    let mapping = mapping_for(&evidence, &branches)?;
    let leafs = evidence.enrich_leafs(&branches, &mapping)?;

    assert_eq!(leafs.len(), evidence.structured.candidates.len());
    assert!(leafs.iter().all(|leaf| {
        leaf.status == "mapped_pending_evidence"
            && leaf.storybook_stage_id.starts_with("kuc-stage:")
            && leaf.kuc_component == "TextCommandSurface"
    }));
    Ok(())
}

#[path = "generic_interaction_mapping/plan_interaction_tests.rs"]
mod plan_interaction_tests;

#[path = "generic_interaction_mapping/consumer_plan_effect_tests.rs"]
mod consumer_plan_effect_tests;

#[path = "generic_interaction_mapping/consumer_plan_provenance_tests.rs"]
mod consumer_plan_provenance_tests;

#[test]
fn consumer_plan_rejects_unusable_run_provenance() -> Result<(), String> {
    let (evidence, branches) = fixture_inputs()?;
    let mapping = mapping_for(&evidence, &branches)?;
    for field in ["run", "source", "profile"] {
        let mut facts = provenance();
        match field {
            "run" => facts.run_id = "invalid run".into(),
            "source" => facts.source_closure_sha256 = "sha256:short".into(),
            _ => facts.profile_fingerprint = format!("sha256:{}", "A".repeat(64)),
        }
        assert!(
            matches!(mapping.consumer_plan(&evidence, &branches, "macos-latest", facts), Err(error) if error.contains("provenance"))
        );
    }
    Ok(())
}

#[test]
fn consumer_plan_rejects_incomplete_mapping_and_unknown_profile() -> Result<(), String> {
    let (evidence, branches) = fixture_inputs()?;
    let mut mapping = mapping_for(&evidence, &branches)?;
    assert!(
        matches!(mapping.consumer_plan(&evidence, &branches, "other", provenance()), Err(error) if error.contains("unsupported"))
    );
    mapping.mappings.pop();
    assert!(
        matches!(mapping.consumer_plan(&evidence, &branches, "macos-latest", provenance()), Err(error) if error.contains("not total"))
    );
    Ok(())
}

#[test]
fn consumer_plan_revalidates_semantics_before_emitting_stages() -> Result<(), String> {
    let (evidence, branches) = fixture_inputs()?;
    let mut valid = mapping_for(&evidence, &branches)?;
    for entry in &mut valid.mappings {
        entry.declared_effect_kind = DeclaredEffectKind::KucRetainedUi;
    }
    valid.consumer_plan(&evidence, &branches, "macos-latest", provenance())?;
    for field in ["interaction", "effect", "component", "evidence"] {
        let mut mapping = mapping_for(&evidence, &branches)?;
        for entry in &mut mapping.mappings {
            entry.declared_effect_kind = DeclaredEffectKind::KucRetainedUi;
        }
        let entry = mapping
            .mappings
            .first_mut()
            .ok_or_else(|| "fixture has no mappings".to_string())?;
        match field {
            "interaction" => entry.interaction = "unknown".into(),
            "effect" => entry.declared_effect_kind = DeclaredEffectKind::InProcessHost,
            "component" => entry.kuc_component = "unresolved:component".into(),
            _ => entry.semantic_evidence.clear(),
        }
        assert!(
            mapping
                .consumer_plan(&evidence, &branches, "macos-latest", provenance())
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn rejects_missing_duplicate_and_unknown_mappings() -> Result<(), String> {
    let (evidence, branches) = fixture_inputs()?;
    let mut missing = mapping_for(&evidence, &branches)?;
    missing.mappings.pop();
    assert!(matches!(
        evidence.enrich_leafs(&branches, &missing),
        Err(error) if error.contains("not total")
    ));

    let mut duplicate = mapping_for(&evidence, &branches)?;
    duplicate.mappings.push(duplicate.mappings[0].clone());
    assert!(matches!(
        evidence.enrich_leafs(&branches, &duplicate),
        Err(error) if error.contains("duplicate")
    ));

    let mut unknown = mapping_for(&evidence, &branches)?;
    unknown.mappings[0].source_candidate_fingerprint = "unknown".into();
    assert!(matches!(
        evidence.enrich_leafs(&branches, &unknown),
        Err(error) if error.contains("missing source candidate")
    ));
    Ok(())
}

#[test]
fn rejects_semantic_drift_and_unresolved_values() -> Result<(), String> {
    let (evidence, branches) = fixture_inputs()?;
    let mut drift = mapping_for(&evidence, &branches)?;
    drift.mappings[0].action_origin_id = "katana:AppAction::Other".into();
    assert!(matches!(
        evidence.enrich_leafs(&branches, &drift),
        Err(error) if error.contains("identity differs")
    ));

    let mut unresolved = mapping_for(&evidence, &branches)?;
    unresolved.mappings[0].kuc_component = "unresolved:component".into();
    assert!(matches!(
        evidence.enrich_leafs(&branches, &unresolved),
        Err(error) if error.contains("unresolved semantic")
    ));
    Ok(())
}

#[test]
fn rejects_a_mapping_without_source_matched_semantic_evidence() -> Result<(), String> {
    let (evidence, branches) = fixture_inputs()?;
    let mut mapping = mapping_for(&evidence, &branches)?;
    mapping.mappings[0].semantic_evidence[0].source_sha256 = "sha256:other".into();

    assert!(matches!(
        evidence.enrich_leafs(&branches, &mapping),
        Err(error) if error.contains("no matching semantic evidence")
    ));
    Ok(())
}

#[test]
fn drag_drop_only_describes_in_process_document_reorder() -> Result<(), String> {
    let (evidence, branches) = fixture_inputs()?;
    let mut mapping = mapping_for(&evidence, &branches)?;
    let entry = &mut mapping.mappings[0];
    entry.interaction = validation::HOST_DRAG_INTERACTION.into();
    entry.action_origin_id = "katana:AppAction::ReorderDocument".into();

    for effect in [
        DeclaredEffectKind::KucRetainedUi,
        DeclaredEffectKind::NativeExternalHost,
    ] {
        entry.declared_effect_kind = effect;
        assert!(validation::validate_semantics(entry).is_err());
    }
    entry.declared_effect_kind = DeclaredEffectKind::InProcessHost;
    validation::validate_semantics(entry)?;
    entry.action_origin_id = "katana:AppAction::SelectDocument".into();
    assert!(validation::validate_semantics(entry).is_err());
    Ok(())
}
