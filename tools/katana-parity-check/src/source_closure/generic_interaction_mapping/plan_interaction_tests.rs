use super::{
    BranchCatalogArtifact, CanonicalLeafBindingEvidence, ConsumerArtifactPlan,
    ConsumerPlanProvenance, DeclaredEffectKind, GenericInteractionMapping, fixture_inputs,
    mapping_for, provenance,
};

#[test]
fn consumer_plan_preserves_each_verified_leaf_interaction() -> Result<(), String> {
    let (evidence, branches) = fixture_inputs()?;
    let mut mapping = mapping_for(&evidence, &branches)?;
    for (index, entry) in mapping.mappings.iter_mut().enumerate() {
        entry.declared_effect_kind = DeclaredEffectKind::KucRetainedUi;
        entry.interaction = if index % 2 == 0 {
            "selection"
        } else {
            "search"
        }
        .into();
    }
    for profile in crate::source_closure::operational_cli::PROFILE_IDS {
        assert_plan_preserves_interactions(&mapping, &evidence, &branches, profile)?;
    }
    Ok(())
}

fn assert_plan_preserves_interactions(
    mapping: &GenericInteractionMapping,
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    profile: &str,
) -> Result<(), String> {
    let facts = provenance();
    let plan = mapping.consumer_plan(evidence, branches, profile, facts.clone())?;
    assert_eq!(plan.schema, "kle.consumer-artifact-plan.v1");
    assert_eq!(plan.profile_id, profile);
    assert_eq!(plan.stages.len(), mapping.mappings.len());
    assert_plan_wire_metadata(&plan, &facts)?;
    assert_stages_match_interactions(&plan, mapping)
}

fn assert_plan_wire_metadata(
    plan: &ConsumerArtifactPlan,
    facts: &ConsumerPlanProvenance,
) -> Result<(), String> {
    let wire = serde_json::to_value(plan).map_err(|error| error.to_string())?;
    assert_eq!(wire["run_id"], facts.run_id);
    assert_eq!(wire["source_closure_sha256"], facts.source_closure_sha256);
    assert_eq!(wire["profile_fingerprint"], facts.profile_fingerprint);
    Ok(())
}

fn assert_stages_match_interactions(
    plan: &ConsumerArtifactPlan,
    mapping: &GenericInteractionMapping,
) -> Result<(), String> {
    for stage in &plan.stages {
        let entry = mapping
            .mappings
            .iter()
            .find(|entry| {
                stage.leaf_id == format!("source-candidate:{}", entry.source_candidate_fingerprint)
            })
            .ok_or_else(|| "plan stage has no mapping".to_string())?;
        assert_eq!(stage.interaction, entry.interaction);
    }
    Ok(())
}
