use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use super::super::super::consumer_artifact_intake::ConsumerArtifactIntake;
use super::super::super::fingerprint::sha256_hex;
use super::super::super::generic_interaction_mapping::{
    ConsumerPlanProvenance, GenericInteractionMapping,
};
use super::super::model::{Bundle, ProfileEvidence};
use super::super::paths::{safe_dir, safe_file};
use crate::source_closure::root_model::CANONICAL_PROFILE_IDS;

const EVIDENCE_FILE: &str = "kle-consumer-artifact-evidence.json";

pub(super) struct ConsumerStageSnapshot {
    pub(super) leaf_id: String,
    pub(super) interaction: String,
    pub(super) stage_id: String,
    pub(super) media_sha256: String,
    pub(super) root_record_hash: String,
}

pub(super) type StageKey = (String, String);
pub(super) type StageMap = BTreeMap<StageKey, ConsumerStageSnapshot>;

pub(super) fn load_profile_stages(
    root: &Path,
    loaded: &super::super::super::load::LoadedArtifacts,
    mapping: &GenericInteractionMapping,
    bundle: &Bundle,
    source_hash: &str,
    profiles: &BTreeMap<&str, &ProfileEvidence>,
) -> Result<StageMap, String> {
    let context = ProfileStageContext {
        root,
        loaded,
        mapping,
        bundle,
        source_hash,
    };
    let mut stages = StageMap::new();
    let mut receipts = BTreeSet::new();
    for profile_id in CANONICAL_PROFILE_IDS {
        let profile = profiles
            .get(profile_id)
            .ok_or_else(|| format!("bundle is missing profile: {profile_id}"))?;
        register_profile_stages(&context, profile_id, profile, &mut stages, &mut receipts)?;
    }
    Ok(stages)
}

struct ProfileStageContext<'a> {
    root: &'a Path,
    loaded: &'a super::super::super::load::LoadedArtifacts,
    mapping: &'a GenericInteractionMapping,
    bundle: &'a Bundle,
    source_hash: &'a str,
}

fn register_profile_stages(
    context: &ProfileStageContext<'_>,
    profile_id: &str,
    profile: &ProfileEvidence,
    stages: &mut StageMap,
    receipts: &mut BTreeSet<String>,
) -> Result<(), String> {
    let validated = load_validated_profile(context, profile_id, profile)?;
    register_receipts(receipts, validated.receipt_fingerprints())?;
    for stage in validated.stages() {
        let key = (stage.leaf_id.clone(), profile_id.to_owned());
        let snapshot = ConsumerStageSnapshot {
            leaf_id: stage.leaf_id.clone(),
            interaction: stage.interaction.clone(),
            stage_id: stage.stage_id.clone(),
            media_sha256: stage.media_sha256.clone(),
            root_record_hash: stage.root_record_hash.clone(),
        };
        if stages.insert(key.clone(), snapshot).is_some() {
            return Err(format!("duplicate consumer stage: {key:?}"));
        }
    }
    Ok(())
}

fn load_validated_profile(
    context: &ProfileStageContext<'_>,
    profile_id: &str,
    profile: &ProfileEvidence,
) -> Result<super::super::super::consumer_artifact_intake::ValidatedConsumerArtifact, String> {
    let plan_bytes = validated_plan_bytes(context, profile_id, profile)?;
    let profile_dir = safe_dir(context.root, &format!("consumer/{profile_id}"))?;
    validate_evidence_hash(&profile_dir, profile_id, profile)?;
    ConsumerArtifactIntake::validate_profile_artifact(&plan_bytes, &profile_dir)
}

fn validated_plan_bytes(
    context: &ProfileStageContext<'_>,
    profile_id: &str,
    profile: &ProfileEvidence,
) -> Result<Vec<u8>, String> {
    let plan = context.mapping.consumer_plan(
        &context.loaded.leaf_manifest.canonical_binding,
        &context.loaded.branch_catalog,
        profile_id,
        ConsumerPlanProvenance {
            run_id: context.bundle.run_id.clone(),
            source_closure_sha256: context.source_hash.to_owned(),
            profile_fingerprint: profile.profile_fingerprint.clone(),
        },
    )?;
    let plan_bytes = serde_json::to_vec(&plan)
        .map_err(|error| format!("failed to serialize consumer plan: {error}"))?;
    if sha256_hex(&plan_bytes) != profile.plan_sha256 {
        return Err(format!(
            "consumer plan hash differs for profile: {profile_id}"
        ));
    }
    Ok(plan_bytes)
}

fn validate_evidence_hash(
    profile_dir: &Path,
    profile_id: &str,
    profile: &ProfileEvidence,
) -> Result<(), String> {
    let evidence_path = safe_file(profile_dir, EVIDENCE_FILE, "consumer evidence")?;
    let evidence_bytes = fs::read(&evidence_path)
        .map_err(|error| format!("consumer evidence cannot be read: {error}"))?;
    if sha256_hex(&evidence_bytes) != profile.evidence_sha256 {
        return Err(format!(
            "consumer evidence hash differs for profile: {profile_id}"
        ));
    }
    Ok(())
}

fn register_receipts(
    used: &mut BTreeSet<String>,
    current: &BTreeSet<String>,
) -> Result<(), String> {
    if !used.is_disjoint(current) {
        return Err("consumer release evidence reuses a receipt across profiles".into());
    }
    used.extend(current.iter().cloned());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{BTreeSet, register_receipts};

    #[test]
    fn cross_profile_receipt_reuse_is_rejected_without_partial_registration() -> Result<(), String>
    {
        let mut used = BTreeSet::from(["first".into()]);
        let reused = BTreeSet::from(["first".into(), "new".into()]);
        assert!(register_receipts(&mut used, &reused).is_err());
        assert_eq!(used, BTreeSet::from(["first".into()]));
        register_receipts(&mut used, &BTreeSet::from(["second".into()]))?;
        assert_eq!(used.len(), 2);
        Ok(())
    }
}
