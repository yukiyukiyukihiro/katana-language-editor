use std::path::Path;

use super::super::fingerprint::sha256_hex;
use super::super::generic_interaction_mapping::{GenericInteractionMapping, valid_digest};
use super::super::operational_cli::{CliOptions, PROFILE_IDS};
#[path = "host_effect_plan/binding_intake.rs"]
mod binding_intake;
#[path = "host_effect_plan/collapse_stage.rs"]
mod collapse_stage;
#[path = "host_effect_plan/identity_binding.rs"]
mod identity_binding;
#[path = "host_effect_plan/plan_wire.rs"]
mod plan_wire;
#[cfg(test)]
use plan_wire::RequirementBindingAnchor;
use plan_wire::{HostEffectPlan, HostEffectStage, HostEffectStages};

#[path = "host_effect_plan/stages.rs"]
mod stages;
use stages::partition_stages;

#[path = "host_effect_plan/stage_selector.rs"]
mod stage_selector;

pub(super) fn emit(options: &CliOptions) -> Result<(), String> {
    let output = Path::new(options.one("output")?);
    if output.exists() {
        return Err(format!(
            "refusing to overwrite host effect plan: {}",
            output.display()
        ));
    }
    let plan = build_plan(options)?;
    super::write_json(output, &plan, "host effect plan")
}

pub(super) fn validate(options: &CliOptions) -> Result<(), String> {
    checked_plan(options).map(|_| ())
}

pub(in crate::source_closure) fn select_collapse(options: &CliOptions) -> Result<(), String> {
    let plan = build_plan(options)?;
    let output = collapse_stage::selection_json(&plan.stages)?;
    println!("{output}");
    Ok(())
}

pub(in crate::source_closure) fn select_stage(options: &CliOptions) -> Result<(), String> {
    let case = binding_intake::reorder::ReorderRoute::parse(options.one("case")?)?;
    let plan = build_plan(options)?;
    let output = stage_selector::selection_json(&plan.stages, case)?;
    println!("{output}");
    Ok(())
}

fn checked_plan(options: &CliOptions) -> Result<(HostEffectPlan, String), String> {
    let plan = build_plan(options)?;
    let path = Path::new(options.one("plan")?);
    let digest = checked_plan_digest(&plan, path)?;
    Ok((plan, digest))
}

fn checked_plan_digest(plan: &HostEffectPlan, path: &Path) -> Result<String, String> {
    let expected = super::canonical_json_bytes(plan, "host effect plan")?;
    let supplied =
        std::fs::read(path).map_err(|error| format!("failed to read host effect plan: {error}"))?;
    compare_plan_bytes(&supplied, &expected)?;
    Ok(sha256_hex(&supplied))
}

pub(super) fn validate_binding(options: &CliOptions) -> Result<(), String> {
    binding_intake::validate(options)
}

pub(super) fn emit_binding(options: &CliOptions) -> Result<(), String> {
    binding_intake::emit(options)
}

fn compare_plan_bytes(supplied: &[u8], expected: &[u8]) -> Result<(), String> {
    if supplied == expected {
        Ok(())
    } else {
        Err("host effect plan does not match the canonical plan".into())
    }
}

fn build_plan(options: &CliOptions) -> Result<HostEffectPlan, String> {
    let profile_id = options.one("profile-id")?;
    ensure_supported_profile(profile_id)?;
    let run_id = options.one("run-id")?;
    ensure_run_id(run_id)?;
    let inputs = super::load_immutable_inputs(options)?;
    inputs
        .validated_membership
        .require_collection_ready(&inputs.manifest.canonical_binding.semantic_memberships)?;
    let profile_fingerprint = profile_fingerprint(&inputs, profile_id)?;
    let (mapping_sha256, mut stages) = build_stages(options, &inputs, profile_id)?;
    collapse_stage::attach_if_present(
        &mut stages,
        &inputs.manifest.canonical_binding.structured,
        &inputs.branches,
    )?;
    Ok(HostEffectPlan {
        schema: "kle.host-effect-plan.v1",
        planned_run_id: run_id.to_owned(),
        profile_id: profile_id.to_owned(),
        source_closure_sha256: inputs.source_sha256,
        profile_fingerprint,
        mapping_sha256,
        stages,
    })
}

fn profile_fingerprint(
    inputs: &super::ImmutableMappingInputs,
    profile_id: &str,
) -> Result<String, String> {
    let profiles = inputs
        .source
        .profiles
        .iter()
        .filter(|record| record.id == profile_id)
        .collect::<Vec<_>>();
    let [profile] = profiles.as_slice() else {
        return Err(
            "host effect plan requires exactly one matching captured source profile".into(),
        );
    };
    if !valid_digest(&profile.fingerprint) {
        return Err("host effect plan requires a captured profile fingerprint".into());
    }
    Ok(profile.fingerprint.clone())
}

fn build_stages(
    options: &CliOptions,
    inputs: &super::ImmutableMappingInputs,
    profile_id: &str,
) -> Result<(String, HostEffectStages), String> {
    let mapping_bytes = std::fs::read(options.one("mapping")?)
        .map_err(|error| format!("failed to read generic interaction mapping: {error}"))?;
    let mapping_sha256 = sha256_hex(&mapping_bytes);
    let mapping = serde_json::from_slice::<GenericInteractionMapping>(&mapping_bytes)
        .map_err(|error| format!("failed to parse generic interaction mapping: {error}"))?;
    let leafs = mapping.enrich(&inputs.manifest.canonical_binding, &inputs.branches)?;
    let stages = partition_stages(leafs, &inputs.manifest.canonical_binding, profile_id)?;
    if stages.in_process_host.is_empty() && stages.native_external_host.is_empty() {
        return Err("host effect plan has no stages for profile".into());
    }
    Ok((mapping_sha256, stages))
}

fn ensure_supported_profile(profile_id: &str) -> Result<(), String> {
    if PROFILE_IDS.contains(&profile_id) {
        Ok(())
    } else {
        Err(format!(
            "unsupported host effect plan profile: {profile_id}"
        ))
    }
}

fn ensure_run_id(run_id: &str) -> Result<(), String> {
    if !run_id.is_empty() && !run_id.chars().any(char::is_whitespace) {
        Ok(())
    } else {
        Err("host effect plan run-id must be nonempty and contain no whitespace".into())
    }
}

#[cfg(test)]
#[path = "host_effect_plan_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "host_effect_plan/collapse_cli_tests.rs"]
mod collapse_cli_tests;
