use super::super::{
    DeclaredEffectKind, GenericInteractionMapping, GenericInteractionMappingEntry, fixed_source,
    reviewed_search::semantic_evidence, validation,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, LeafStatusRecord},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    structured_leaf_candidates::StructuredLeafCandidate,
};

const CANDIDATE: &str = "sha256:3672e017ec1bfab82e11d45c25d8d41cd613db2e86c9be6548d0fa85a1bbe1e8";
const STATUS: &str = "crates/katana-ui/src/views/top_bar/status_bar.rs";
const STATUS_SHA: &str = "sha256:0d6b6328533cd82a41b9370b2b407dd063ad78d3b6a48e82177f1c3472ba2496";
const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const DISPATCH_SHA: &str =
    "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315";

pub(super) fn inspect(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    sources: &[(&str, &str, &str)],
) -> Result<GenericInteractionMapping, String> {
    verify_sources(sources)?;
    let candidate = evidence
        .structured
        .candidates
        .iter()
        .find(|candidate| candidate.identity_fingerprint == CANDIDATE)
        .ok_or("reviewed problem count toggle has no source candidate")?;
    let leaves = evidence.project_leafs(branches)?;
    let leaf = leaves
        .iter()
        .find(|leaf| leaf.source_candidate_fingerprint == CANDIDATE)
        .ok_or("reviewed problem count toggle has no projected leaf")?;
    let entry = mapping(leaf, candidate);
    validation::validate_identity(leaf, &entry, candidate)?;
    validation::validate_semantics(&entry)?;
    Ok(GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings: vec![entry],
    })
}

fn verify_sources(sources: &[(&str, &str, &str)]) -> Result<(), String> {
    let status = fixed_source(sources, STATUS, STATUS_SHA)?;
    let dispatch = fixed_source(sources, DISPATCH, DISPATCH_SHA)?;
    if !status.contains("problems_count_format")
        || !status.contains("action = Some(AppAction::ToggleProblemsPanel);")
        || !dispatch.contains(
            "AppAction::ToggleProblemsPanel => self.state.diagnostics.is_panel_open ^= true,",
        )
    {
        return Err("fixed problem count toggle route differs".into());
    }
    Ok(())
}

fn mapping(
    leaf: &LeafStatusRecord,
    candidate: &StructuredLeafCandidate,
) -> GenericInteractionMappingEntry {
    let binding = &candidate.requirement_binding;
    GenericInteractionMappingEntry {
        source_candidate_fingerprint: candidate.identity_fingerprint.clone(),
        requirement_origin_span: leaf.requirement_origin.span.clone(),
        source_branch_id: binding.branch_id.clone(),
        action_origin_id: "katana:AppAction::ToggleProblemsPanel".into(),
        required_profile_ids: leaf.required_profile_ids.clone(),
        interaction: "accessibility_activation".into(),
        visible_path: ["Status bar", "Problem count"].map(str::to_owned).into(),
        state_preconditions: vec![
            "A problem count is presented for the selected diagnostic scope".into(),
            "The status bar's problem count segment is activated".into(),
        ],
        kuc_component: "StatusBar retained root and SegmentPressed event".into(),
        kle_public_show_signature:
            "KucRootBinding::show_current_unforwarded(&mut self, ui: &mut egui::Ui)".into(),
        kle_opaque_transit:
            "The problem count segment identifier reaches the host once. The host owns the panel's open state".into(),
        declared_effect_kind: DeclaredEffectKind::NativeExternalHost,
        semantic_evidence: vec![semantic_evidence(binding)],
    }
}
