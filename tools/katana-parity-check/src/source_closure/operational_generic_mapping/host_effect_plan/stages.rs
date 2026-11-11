use std::collections::BTreeMap;

use crate::source_closure::{
    artifact_model::LeafStatusRecord, canonical_leaf_binding::CanonicalLeafBindingEvidence,
    generic_interaction_mapping::DeclaredEffectKind,
    structured_leaf_candidates::StructuredLeafCandidate,
};

use super::plan_wire::{HostEffectStage, HostEffectStages, RequirementBindingAnchor};

pub(super) fn partition_stages(
    leafs: Vec<LeafStatusRecord>,
    binding: &CanonicalLeafBindingEvidence,
    profile_id: &str,
) -> Result<HostEffectStages, String> {
    let candidates = binding
        .structured
        .candidates
        .iter()
        .map(|candidate| (candidate.identity_fingerprint.as_str(), candidate))
        .collect::<BTreeMap<_, _>>();
    let mut stages = HostEffectStages::default();
    for leaf in applicable_leafs(leafs, profile_id) {
        let candidate = candidate_for_leaf(&candidates, &leaf)?;
        let (effect, stage) = host_effect_stage(leaf, candidate)?;
        append_stage(&mut stages, effect, stage);
    }
    Ok(stages)
}

fn applicable_leafs(
    leafs: Vec<LeafStatusRecord>,
    profile_id: &str,
) -> impl Iterator<Item = LeafStatusRecord> + '_ {
    leafs
        .into_iter()
        .filter(move |leaf| leaf.required_profile_ids.iter().any(|id| id == profile_id))
}

fn candidate_for_leaf<'a>(
    candidates: &'a BTreeMap<&'a str, &'a StructuredLeafCandidate>,
    leaf: &LeafStatusRecord,
) -> Result<&'a StructuredLeafCandidate, String> {
    candidates
        .get(leaf.source_candidate_fingerprint.as_str())
        .copied()
        .ok_or_else(|| "host effect plan candidate is missing from canonical binding".to_string())
}

fn host_effect_stage(
    leaf: LeafStatusRecord,
    candidate: &StructuredLeafCandidate,
) -> Result<(DeclaredEffectKind, HostEffectStage), String> {
    let effect = DeclaredEffectKind::parse(&leaf.declared_effect_kind)
        .ok_or_else(|| "enriched leaf has unsupported effect kind".to_string())?;
    let stage = HostEffectStage {
        leaf_id: leaf.leaf_id,
        source_candidate_fingerprint: leaf.source_candidate_fingerprint,
        effect_kind: effect.as_str().into(),
        source_branch_ids: leaf.source_branches,
        action_origin_ids: leaf.action_origin_ids,
        source_action_route: candidate.route.clone(),
        requirement_binding: RequirementBindingAnchor::from(&candidate.requirement_binding),
        collapse_relation: None,
    };
    Ok((effect, stage))
}

fn append_stage(stages: &mut HostEffectStages, effect: DeclaredEffectKind, stage: HostEffectStage) {
    match effect {
        DeclaredEffectKind::InProcessHost => stages.in_process_host.push(stage),
        DeclaredEffectKind::NativeExternalHost => stages.native_external_host.push(stage),
        DeclaredEffectKind::KucRetainedUi => {}
    }
}
