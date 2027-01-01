use std::path::Path;

use super::super::super::{
    functional_frame_intake::{
        checked_binding_bytes, matches_active_collapse_binding, matches_text_commit_binding,
    },
    generic_interaction_mapping::reviewed_text_edit::matches_reviewed_host_update,
};
use super::{CliOptions, checked_plan, collapse_stage, identity_binding, sha256_hex};

#[path = "binding_intake/markdown_jump.rs"]
mod markdown_jump;
#[path = "binding_intake/reorder.rs"]
pub(super) mod reorder;

const SCHEMA: &str = "kle.host-effect-binding-diagnostic.v2";

#[derive(PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct BindingRecord {
    schema: String,
    run_id: String,
    profile_id: String,
    profile_fingerprint: String,
    source_closure_sha256: String,
    mapping_sha256: String,
    host_effect_plan_sha256: String,
    leaf_id: String,
    source_candidate_fingerprint: String,
    functional_source_binding_sha256: String,
}

pub(super) fn emit(options: &CliOptions) -> Result<(), String> {
    let (plan, plan_sha256) = checked_plan(options)?;
    let binding = checked_binding_bytes(Path::new(options.one("artifact-dir")?))?;
    let record = construct_record(&plan, plan_sha256, options.one("leaf-id")?, &binding)?;
    super::super::write_json(
        Path::new(options.one("output")?),
        &record,
        "host effect binding",
    )
}

fn construct_record(
    plan: &super::HostEffectPlan,
    host_effect_plan_sha256: String,
    leaf_id: &str,
    binding: &[u8],
) -> Result<BindingRecord, String> {
    let stage = unique_in_process_stage(plan, leaf_id)?;
    validate_effect_route(stage, binding)?;
    let record = BindingRecord {
        schema: SCHEMA.into(),
        run_id: plan.planned_run_id.clone(),
        profile_id: plan.profile_id.clone(),
        profile_fingerprint: plan.profile_fingerprint.clone(),
        source_closure_sha256: plan.source_closure_sha256.clone(),
        mapping_sha256: plan.mapping_sha256.clone(),
        host_effect_plan_sha256,
        leaf_id: stage.leaf_id.clone(),
        source_candidate_fingerprint: stage.source_candidate_fingerprint.clone(),
        functional_source_binding_sha256: sha256_hex(binding),
    };
    validate_identity(plan, &record)?;
    Ok(record)
}

fn unique_in_process_stage<'a>(
    plan: &'a super::HostEffectPlan,
    leaf_id: &str,
) -> Result<&'a super::HostEffectStage, String> {
    let matches = plan
        .stages
        .in_process_host
        .iter()
        .filter(|stage| stage.leaf_id == leaf_id)
        .collect::<Vec<_>>();
    let [stage] = matches.as_slice() else {
        return Err("host effect binding requires exactly one matching in-process stage".into());
    };
    Ok(stage)
}

fn validate_effect_route(stage: &super::HostEffectStage, binding: &[u8]) -> Result<(), String> {
    match stage.source_action_route.action_variant.as_str() {
        "UpdateBuffer" => validate_text_update_route(stage, binding),
        "ReorderDocument" => reorder::validate(stage, binding),
        "SelectDocumentAndJump" => markdown_jump::validate(stage, binding),
        "ToggleCollapseTabGroup" => validate_collapse_route(stage, binding),
        action => Err(format!("unsupported host effect binding action: {action}")),
    }
}

pub(super) fn validate(options: &CliOptions) -> Result<(), String> {
    let (plan, plan_sha256) = checked_plan(options)?;
    let record = read_record(options, &plan_sha256)?;
    let binding = checked_binding_bytes(Path::new(options.one("artifact-dir")?))?;
    if construct_record(&plan, plan_sha256, &record.leaf_id, &binding)? != record {
        return Err(
            "host effect binding differs from the checked plan or functional source".into(),
        );
    }
    println!("Diagnostic binding consistent; producer and execution are not authenticated.");
    Ok(())
}

fn validate_collapse_route(stage: &super::HostEffectStage, binding: &[u8]) -> Result<(), String> {
    let anchor = &stage.requirement_binding;
    if !collapse_stage::matches_reviewed_stage(stage)
        || !matches_active_collapse_binding(
            binding,
            (
                &anchor.source_path,
                anchor.span_start_line,
                anchor.span_end_line,
                &anchor.source_sha256,
            ),
        )?
    {
        return Err("unsupported host effect binding: no reviewed branch-specific source route matches the functional case".into());
    }
    Ok(())
}
fn validate_text_update_route(
    stage: &super::HostEffectStage,
    binding: &[u8],
) -> Result<(), String> {
    let anchor = &stage.requirement_binding;
    let lines = (anchor.span_start_line, anchor.span_end_line);
    if stage.effect_kind != "in_process_host_effect"
        || stage.action_origin_ids != ["katana:AppAction::UpdateBuffer"]
        || !matches_reviewed_host_update(
            &stage.source_candidate_fingerprint,
            &stage.source_branch_ids,
            (
                &anchor.source_path,
                &anchor.source_sha256,
                lines,
                &anchor.source_excerpt_sha256,
            ),
        )
        || !matches_text_commit_binding(
            binding,
            (&anchor.source_path, lines.0, lines.1, &anchor.source_sha256),
        )?
    {
        return Err("unsupported host effect binding: functional text commit differs from the reviewed UpdateBuffer route".into());
    }
    Ok(())
}

fn read_record(options: &CliOptions, expected_plan_sha256: &str) -> Result<BindingRecord, String> {
    let bytes = std::fs::read(options.one("record")?)
        .map_err(|error| format!("failed to read host effect binding record: {error}"))?;
    let record: BindingRecord = serde_json::from_slice(&bytes)
        .map_err(|error| format!("invalid host effect binding record: {error}"))?;
    if record.schema != SCHEMA {
        return Err("unsupported host effect binding record schema".into());
    }
    if record.host_effect_plan_sha256 != expected_plan_sha256 {
        return Err("host effect binding plan digest mismatch".into());
    }
    Ok(record)
}

fn validate_identity(plan: &super::HostEffectPlan, record: &BindingRecord) -> Result<(), String> {
    identity_binding::validate(
        plan,
        &identity_binding::Identity {
            run_id: &record.run_id,
            profile_id: &record.profile_id,
            profile_fingerprint: &record.profile_fingerprint,
            source_closure_sha256: &record.source_closure_sha256,
            mapping_sha256: &record.mapping_sha256,
            leaf_id: &record.leaf_id,
            source_candidate_fingerprint: &record.source_candidate_fingerprint,
        },
    )
}

#[cfg(test)]
#[path = "binding_intake_tests.rs"]
pub(super) mod tests;
