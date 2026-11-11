use super::{compare_plan_bytes, ensure_run_id, ensure_supported_profile, partition_stages};
use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::ValidationContext;
use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::tests::OpenFixture;

#[test]
fn joins_identity_against_actual_host_effect_plan() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    let manifest = fixture.manifest()?;
    let profile_id = ["macos-latest", "windows-latest", "ubuntu-latest"]
        .into_iter()
        .find(|id| {
            manifest
                .leafs
                .iter()
                .filter(|leaf| leaf.required_profile_ids.iter().any(|p| p == *id))
                .count()
                >= 3
        })
        .ok_or("fixture lacks a profile population")?;
    let mapping = mapping_for_fixture(&fixture, profile_id)?;
    let leafs = mapping.enrich(&fixture.binding, &fixture.branches)?;
    let stages = partition_stages(leafs, &fixture.binding, profile_id)?;
    let plan = super::HostEffectPlan {
        schema: "kle.host-effect-plan.v1",
        planned_run_id: "run".into(),
        profile_id: profile_id.into(),
        source_closure_sha256: "source-hash".into(),
        profile_fingerprint: "profile-hash".into(),
        mapping_sha256: "mapping-hash".into(),
        stages,
    };
    let stage = plan.stages.in_process_host.first().ok_or("missing stage")?;
    assert_identity_binding(&plan, stage)?;
    Ok(())
}

fn assert_identity_binding(
    plan: &super::HostEffectPlan,
    stage: &super::HostEffectStage,
) -> Result<(), String> {
    let mut identity = super::identity_binding::Identity {
        run_id: "run",
        profile_id: &plan.profile_id,
        profile_fingerprint: "profile-hash",
        source_closure_sha256: "source-hash",
        mapping_sha256: "mapping-hash",
        leaf_id: &stage.leaf_id,
        source_candidate_fingerprint: &stage.source_candidate_fingerprint,
    };
    super::identity_binding::validate(plan, &identity)?;
    identity.run_id = "other-run";
    assert!(super::identity_binding::validate(plan, &identity).is_err());
    Ok(())
}

fn mapping_for_fixture(
    fixture: &OpenFixture,
    profile_id: &str,
) -> Result<super::GenericInteractionMapping, String> {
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

fn assert_effect_partitions(stages: &super::HostEffectStages) {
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

fn assert_partition_anchors(
    fixture: &OpenFixture,
    stages: &super::HostEffectStages,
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

#[test]
fn partitions_real_candidate_anchors_by_effect_and_profile() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    let manifest = fixture.manifest()?;
    let profile_id = ["macos-latest", "windows-latest", "ubuntu-latest"]
        .into_iter()
        .find(|profile_id| {
            let matching = manifest
                .leafs
                .iter()
                .filter(|leaf| leaf.required_profile_ids.iter().any(|id| id == *profile_id))
                .count();
            matching >= 3
        })
        .ok_or("fixture lacks a profile-partition regression population")?;
    let mapping = mapping_for_fixture(&fixture, profile_id)?;
    let leafs = mapping.enrich(&fixture.binding, &fixture.branches)?;
    let stages = partition_stages(leafs.clone(), &fixture.binding, profile_id)?;

    assert_effect_partitions(&stages);
    let all_profile_leafs = manifest
        .leafs
        .iter()
        .filter(|leaf| leaf.required_profile_ids.iter().any(|id| id == profile_id))
        .count();
    assert!(all_profile_leafs > stages.in_process_host.len() + stages.native_external_host.len());
    assert_profile_excludes_external_stage(leafs, &fixture, profile_id, &stages)?;
    assert_partition_anchors(&fixture, &stages)?;

    Ok(())
}

fn assert_profile_excludes_external_stage(
    mut leafs: Vec<super::super::super::artifact_model::LeafStatusRecord>,
    fixture: &OpenFixture,
    profile_id: &str,
    stages: &super::HostEffectStages,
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

#[test]
fn rejects_untrusted_profile_and_run_id_values() {
    assert!(ensure_supported_profile("other").is_err());
    assert!(ensure_run_id("").is_err());
    assert!(ensure_run_id("run id").is_err());
}

#[test]
fn plan_byte_contract_rejects_altered_duplicate_and_reformatted_payloads() {
    let canonical = b"{\n  \"schema\": \"kle.host-effect-plan.v1\"\n}\n";
    assert!(compare_plan_bytes(canonical, canonical).is_ok());
    assert!(
        compare_plan_bytes(
            b"{\n  \"schema\": \"kle.host-effect-plan.v1\",\n  \"unexpected\": true\n}\n",
            canonical
        )
        .is_err()
    );
    assert!(compare_plan_bytes(
        b"{\n  \"schema\": \"kle.host-effect-plan.v1\",\n  \"schema\": \"kle.host-effect-plan.v1\"\n}\n",
        canonical
    )
    .is_err());
    assert!(compare_plan_bytes(b"{\"schema\":\"kle.host-effect-plan.v1\"}\n", canonical).is_err());
}

#[test]
fn host_effect_emitters_do_not_write_for_invalid_profile() -> Result<(), String> {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let output = std::env::temp_dir().join(format!(
        "kle-host-effect-plan-{}-{nonce}.json",
        std::process::id()
    ));
    for operation in ["emit-host-effect-plan", "emit-host-effect-binding"] {
        let args = [
            operation,
            "--output",
            output.to_str().ok_or("invalid fixture path")?,
            "--profile-id",
            "other",
            "--run-id",
            "run",
        ]
        .map(str::to_owned);
        assert!(matches!(
            crate::source_closure::operational_lifecycle::run_cli(&args),
            Err(error) if error == "unsupported host effect plan profile: other"
        ));
        assert!(!output.exists());
    }
    Ok(())
}
