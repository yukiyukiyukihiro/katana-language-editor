use super::{compare_plan_bytes, ensure_run_id, ensure_supported_profile, partition_stages};
use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::ValidationContext;
use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::tests::OpenFixture;

#[path = "host_effect_plan/partition_tests.rs"]
mod partition_tests;
use partition_tests::{
    assert_effect_partitions, assert_partition_anchors, assert_profile_excludes_external_stage,
    mapping_for_fixture,
};
#[path = "host_effect_plan/fixture_plan_tests.rs"]
mod fixture_plan;

#[test]
fn joins_identity_against_actual_host_effect_plan() -> Result<(), String> {
    let plan = fixture_plan::build()?;
    let stage = plan.stages.in_process_host.first().ok_or("missing stage")?;
    assert_identity_binding(&plan, stage)?;
    super::binding_intake::tests::assert_issued_plan_digest_and_record_reader(&plan)?;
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
