use super::{OpenFixture, partition_stages};

pub(super) fn mapping_for_fixture(
    fixture: &OpenFixture,
    profile_id: &str,
) -> Result<super::super::GenericInteractionMapping, String> {
    let manifest = fixture.manifest()?;
    let mut target_index = 0;
    let entries = fixture
        .binding
        .structured
        .candidates
        .iter()
        .map(|candidate| {
            mapping_entry_for_fixture(candidate, &manifest, profile_id, &mut target_index)
        })
        .collect::<Result<Vec<serde_json::Value>, String>>()?;
    serde_json::from_value(serde_json::json!({
        "schema": "generic-interaction-mapping-v2",
        "mappings": entries,
    }))
    .map_err(|error| error.to_string())
}

fn mapping_entry_for_fixture(
    candidate: &crate::source_closure::structured_leaf_candidates::StructuredLeafCandidate,
    manifest: &crate::source_closure::artifact_model::LeafManifestArtifact,
    profile_id: &str,
    target_index: &mut usize,
) -> Result<serde_json::Value, String> {
    let leaf = manifest
        .leafs
        .iter()
        .find(|leaf| leaf.source_candidate_fingerprint == candidate.identity_fingerprint)
        .ok_or("projected candidate missing")?;
    let effect = fixture_effect(leaf, profile_id, target_index);
    Ok(serde_json::json!({
        "source_candidate_fingerprint": candidate.identity_fingerprint,
        "requirement_origin_span": leaf.requirement_origin.span,
        "source_branch_id": leaf.source_branches[0],
        "action_origin_id": leaf.action_origin_ids[0],
        "required_profile_ids": leaf.required_profile_ids,
        "interaction": "toolbar_activation", "visible_path": ["editor", "toolbar"],
        "state_preconditions": ["editable"], "kuc_component": "TextCommandSurface",
        "kle_public_show_signature": "EguiLanguageEditor::show", "kle_opaque_transit": "opaque-transit",
        "declared_effect_kind": effect,
        "semantic_evidence": [{
            "source_path": candidate.requirement_binding.source_path,
            "source_sha256": candidate.requirement_binding.source_sha256,
            "branch_id": candidate.requirement_binding.branch_id,
            "span_start_line": candidate.requirement_binding.span_start_line,
            "span_end_line": candidate.requirement_binding.span_end_line,
            "source_excerpt_sha256": candidate.requirement_binding.source_excerpt_sha256
        }]
    }))
}

fn fixture_effect(
    leaf: &crate::source_closure::artifact_model::LeafStatusRecord,
    profile_id: &str,
    target_index: &mut usize,
) -> &'static str {
    if !leaf.required_profile_ids.iter().any(|id| id == profile_id) {
        return "native_external_host_effect";
    }
    let effect = match *target_index {
        0 => "kuc_retained_ui_effect",
        1 => "in_process_host_effect",
        2 => "native_external_host_effect",
        _ => "kuc_retained_ui_effect",
    };
    *target_index += 1;
    effect
}

pub(super) fn assert_effect_partitions(stages: &super::super::HostEffectStages) {
    assert!(!stages.in_process_host.is_empty());
    assert!(!stages.native_external_host.is_empty());
    assert!(
        stages
            .in_process_host
            .iter()
            .all(|stage| stage.effect_kind == "in_process_host_effect")
    );
    assert!(
        stages
            .native_external_host
            .iter()
            .all(|stage| stage.effect_kind == "native_external_host_effect")
    );
}

pub(super) fn assert_partition_anchors(
    fixture: &OpenFixture,
    stages: &super::super::HostEffectStages,
) -> Result<(), String> {
    for stage in stages
        .in_process_host
        .iter()
        .chain(stages.native_external_host.iter())
    {
        let candidate = fixture
            .binding
            .structured
            .candidates
            .iter()
            .find(|candidate| candidate.identity_fingerprint == stage.source_candidate_fingerprint)
            .ok_or("partitioned candidate missing from canonical binding")?;
        assert_eq!(
            serde_json::to_value(&stage.source_action_route).map_err(|error| error.to_string())?,
            serde_json::to_value(&candidate.route).map_err(|error| error.to_string())?
        );
        assert_eq!(
            stage.requirement_binding.source_sha256,
            candidate.requirement_binding.source_sha256
        );
        assert_eq!(
            stage.requirement_binding.source_excerpt_sha256,
            candidate.requirement_binding.source_excerpt_sha256
        );
    }
    Ok(())
}

pub(super) fn assert_profile_excludes_external_stage(
    mut leafs: Vec<crate::source_closure::artifact_model::LeafStatusRecord>,
    fixture: &OpenFixture,
    profile_id: &str,
    stages: &super::super::HostEffectStages,
) -> Result<(), String> {
    let external = stages
        .native_external_host
        .first()
        .ok_or("fixture lacks an external stage")?;
    let leaf = leafs
        .iter_mut()
        .find(|leaf| leaf.leaf_id == external.leaf_id)
        .ok_or("fixture lacks the external leaf")?;
    leaf.required_profile_ids.retain(|id| id != profile_id);
    let filtered = partition_stages(leafs, &fixture.binding, profile_id)?;
    assert_eq!(filtered.in_process_host.len(), stages.in_process_host.len());
    assert_eq!(
        filtered.native_external_host.len() + 1,
        stages.native_external_host.len()
    );
    assert!(
        filtered
            .native_external_host
            .iter()
            .all(|stage| stage.leaf_id != external.leaf_id)
    );
    Ok(())
}
