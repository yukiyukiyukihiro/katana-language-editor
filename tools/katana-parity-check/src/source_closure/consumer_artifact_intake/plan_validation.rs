use super::super::root_model::CANONICAL_PROFILE_IDS;
use super::files;
use super::model::{EVIDENCE_SCHEMA, Evidence, PLAN_SCHEMA, Plan};
use std::collections::BTreeSet;

pub(super) const KUC_INTERACTIONS: [&str; 10] = [
    "text_input",
    "ime_commit",
    "selection",
    "scroll",
    "toolbar_activation",
    "floating_toolbar",
    "search",
    "context_menu",
    "accessibility_activation",
    "viewport_resize",
];

pub(super) fn validate_plan(plan: &Plan) -> Result<(), String> {
    if plan.schema != PLAN_SCHEMA {
        return Err(format!(
            "unsupported consumer artifact plan schema: {}",
            plan.schema
        ));
    }
    validate_provenance(
        &plan.run_id,
        &plan.source_closure_sha256,
        &plan.profile_fingerprint,
    )?;
    validate_plan_profile(plan)?;
    validate_plan_stages(plan)
}

fn validate_plan_profile(plan: &Plan) -> Result<(), String> {
    if CANONICAL_PROFILE_IDS.contains(&plan.profile_id.as_str()) {
        Ok(())
    } else {
        Err(format!(
            "consumer artifact profile is not canonical: {}",
            plan.profile_id
        ))
    }
}

fn validate_plan_stages(plan: &Plan) -> Result<(), String> {
    if plan.stages.is_empty() {
        return Err("consumer artifact plan has no stages".into());
    }
    let mut leaves = BTreeSet::new();
    for stage in &plan.stages {
        if stage.leaf_id.trim().is_empty()
            || stage.interaction.trim().is_empty()
            || !KUC_INTERACTIONS.contains(&stage.interaction.as_str())
        {
            return Err("consumer artifact plan contains an invalid stage".into());
        }
        if !leaves.insert(&stage.leaf_id) {
            return Err(format!(
                "consumer artifact plan has duplicate leaf: {}",
                stage.leaf_id
            ));
        }
    }
    Ok(())
}

pub(super) fn validate_evidence_header(plan: &Plan, evidence: &Evidence) -> Result<(), String> {
    if evidence.schema != EVIDENCE_SCHEMA {
        return Err(format!(
            "unsupported consumer artifact evidence schema: {}",
            evidence.schema
        ));
    }
    if plan.run_id != evidence.run_id
        || plan.source_closure_sha256 != evidence.source_closure_sha256
        || plan.profile_fingerprint != evidence.profile_fingerprint
        || plan.profile_id != evidence.profile_id
    {
        return Err("consumer artifact evidence provenance differs from the plan".into());
    }
    if evidence.stages.is_empty() {
        return Err("consumer artifact evidence has no stages".into());
    }
    Ok(())
}

fn validate_provenance(run_id: &str, source: &str, profile: &str) -> Result<(), String> {
    if run_id.trim().is_empty()
        || run_id.chars().any(char::is_whitespace)
        || !files::prefixed_sha256(source)
        || !files::prefixed_sha256(profile)
    {
        return Err("consumer artifact provenance is invalid".into());
    }
    Ok(())
}
