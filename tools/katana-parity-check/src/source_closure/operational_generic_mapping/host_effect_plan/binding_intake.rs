use std::path::Path;

use super::super::super::{
    functional_frame_intake::{
        checked_binding_bytes, matches_active_collapse_binding, matches_text_commit_binding,
    },
    generic_interaction_mapping::reviewed_text_edit::matches_reviewed_host_update,
};
use super::{CliOptions, build_plan, compare_plan_bytes, identity_binding, sha256_hex};

#[path = "binding_intake/markdown_jump.rs"]
mod markdown_jump;
#[path = "binding_intake/reorder.rs"]
mod reorder;

#[derive(PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct BindingRecord {
    schema: String,
    run_id: String,
    profile_id: String,
    profile_fingerprint: String,
    source_closure_sha256: String,
    mapping_sha256: String,
    leaf_id: String,
    source_candidate_fingerprint: String,
    functional_source_binding_sha256: String,
}

pub(super) fn emit(options: &CliOptions) -> Result<(), String> {
    let plan = checked_plan(options)?;
    let binding = checked_binding_bytes(Path::new(options.one("artifact-dir")?))?;
    let record = construct_record(&plan, options.one("leaf-id")?, &binding)?;
    super::super::write_json(
        Path::new(options.one("output")?),
        &record,
        "host effect binding",
    )
}

fn construct_record(
    plan: &super::HostEffectPlan,
    leaf_id: &str,
    binding: &[u8],
) -> Result<BindingRecord, String> {
    let matches = plan
        .stages
        .in_process_host
        .iter()
        .filter(|stage| stage.leaf_id == leaf_id)
        .collect::<Vec<_>>();
    let [stage] = matches.as_slice() else {
        return Err("host effect binding requires exactly one matching in-process stage".into());
    };
    match stage.source_action_route.action_variant.as_str() {
        "UpdateBuffer" => validate_text_update_route(stage, binding)?,
        "ReorderDocument" => reorder::validate(stage, binding)?,
        "SelectDocumentAndJump" => markdown_jump::validate(stage, binding)?,
        "ToggleCollapseTabGroup" => validate_collapse_route(stage, binding)?,
        action => return Err(format!("unsupported host effect binding action: {action}")),
    }
    let record = BindingRecord {
        schema: "kle.host-effect-binding-diagnostic.v1".into(),
        run_id: plan.planned_run_id.clone(),
        profile_id: plan.profile_id.clone(),
        profile_fingerprint: plan.profile_fingerprint.clone(),
        source_closure_sha256: plan.source_closure_sha256.clone(),
        mapping_sha256: plan.mapping_sha256.clone(),
        leaf_id: stage.leaf_id.clone(),
        source_candidate_fingerprint: stage.source_candidate_fingerprint.clone(),
        functional_source_binding_sha256: sha256_hex(binding),
    };
    validate_identity(plan, &record)?;
    Ok(record)
}

pub(super) fn validate(options: &CliOptions) -> Result<(), String> {
    let plan = checked_plan(options)?;
    let record = read_record(options)?;
    let binding = checked_binding_bytes(Path::new(options.one("artifact-dir")?))?;
    if construct_record(&plan, &record.leaf_id, &binding)? != record {
        return Err(
            "host effect binding differs from the checked plan or functional source".into(),
        );
    }
    println!("Diagnostic binding consistent; producer and execution are not authenticated.");
    Ok(())
}

fn checked_plan(options: &CliOptions) -> Result<super::HostEffectPlan, String> {
    let plan = build_plan(options)?;
    let expected = super::super::canonical_json_bytes(&plan, "host effect plan")?;
    let supplied = std::fs::read(options.one("plan")?)
        .map_err(|error| format!("failed to read host effect plan: {error}"))?;
    compare_plan_bytes(&supplied, &expected)?;
    Ok(plan)
}

fn validate_collapse_route(stage: &super::HostEffectStage, binding: &[u8]) -> Result<(), String> {
    let anchor = &stage.requirement_binding;
    let relation = stage
        .collapse_relation
        .as_ref()
        .ok_or("host effect stage lacks a checked collapse relation")?;
    if stage.effect_kind != "in_process_host_effect"
        || stage.source_action_route.action_variant != "ToggleCollapseTabGroup"
        || !relation.matches_candidate(&stage.source_candidate_fingerprint)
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

fn read_record(options: &CliOptions) -> Result<BindingRecord, String> {
    let bytes = std::fs::read(options.one("record")?)
        .map_err(|error| format!("failed to read host effect binding record: {error}"))?;
    let record: BindingRecord = serde_json::from_slice(&bytes)
        .map_err(|error| format!("invalid host effect binding record: {error}"))?;
    if record.schema != "kle.host-effect-binding-diagnostic.v1" {
        return Err("unsupported host effect binding record schema".into());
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
mod tests {
    use super::BindingRecord;

    #[test]
    fn rejects_missing_duplicate_and_unknown_record_fields() {
        let record = r#"{"schema":"kle.host-effect-binding-diagnostic.v1","run_id":"run","profile_id":"profile","profile_fingerprint":"profile-hash","source_closure_sha256":"source-hash","mapping_sha256":"mapping-hash","leaf_id":"leaf","source_candidate_fingerprint":"candidate","functional_source_binding_sha256":"binding-hash"}"#;
        assert!(serde_json::from_str::<BindingRecord>(record).is_ok());
        for invalid in [
            record.replace(",\"functional_source_binding_sha256\":\"binding-hash\"", ""),
            record.replace(
                "\"run_id\":\"run\"",
                "\"run_id\":\"run\",\"run_id\":\"other\"",
            ),
            record.replace("\"run_id\":\"run\"", "\"run_id\":\"run\",\"unknown\":true"),
        ] {
            assert!(serde_json::from_str::<BindingRecord>(&invalid).is_err());
        }
    }
}
