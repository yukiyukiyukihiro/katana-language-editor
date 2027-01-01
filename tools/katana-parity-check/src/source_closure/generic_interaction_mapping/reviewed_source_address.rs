use super::super::{
    DeclaredEffectKind, GenericInteractionMapping, GenericInteractionMappingEntry, fixed_source,
    reviewed_search::semantic_evidence, validation,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, LeafStatusRecord},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    structured_leaf_candidates::StructuredLeafCandidate,
};

const CANDIDATE: &str = "sha256:9b5cf8bb95d20ba930e46d6da7f93abdfca491a9f1efda89df0a633f281cea94";
const UI: &str = "crates/katana-ui/src/views/top_bar/url_source.rs";
const UI_SHA256: &str = "sha256:8777a0b8b8b7d7bb4c257048332754a93a73d616190be7bd80fff219e50788e7";
const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const DISPATCH_SHA256: &str =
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
        .ok_or("reviewed source-address submission candidate is missing")?;
    let leafs = evidence.project_leafs(branches)?;
    let leaf = leafs
        .iter()
        .find(|leaf| leaf.source_candidate_fingerprint == CANDIDATE)
        .ok_or("reviewed source-address submission candidate has no projected leaf")?;
    let entry = mapping(leaf, candidate);
    validation::validate_identity(leaf, &entry, candidate)?;
    validation::validate_semantics(&entry)?;
    Ok(GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings: vec![entry],
    })
}

fn verify_sources(sources: &[(&str, &str, &str)]) -> Result<(), String> {
    let ui = fixed_source(sources, UI, UI_SHA256)?;
    let dispatch = fixed_source(sources, DISPATCH, DISPATCH_SHA256)?;
    let markers = [
        "input.key_pressed(egui::Key::Enter)",
        "if open && !state.input.trim().is_empty() {",
        "action = Some(AppAction::OpenUrl(state.input.clone()));",
    ];
    if !markers.iter().all(|marker| ui.contains(marker))
        || !dispatch.contains("AppAction::OpenUrl(url) => self.handle_open_url(ctx, url),")
    {
        return Err("fixed source-address submission marker differs".into());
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
        action_origin_id: "katana:AppAction::OpenUrl".into(),
        required_profile_ids: leaf.required_profile_ids.clone(),
        interaction: "accessibility_activation".into(),
        visible_path: ["Tab toolbar", "Source address", "Open"].map(str::to_owned).into(),
        state_preconditions: vec![
            "The source-address strip is visible and its address field has nonblank input".into(),
            "The Open button or focused address-field Enter activates the current submission".into(),
        ],
        kuc_component: "SourceAddressStrip retained root and source submission port".into(),
        kle_public_show_signature:
            "KucRootBinding::show_current_unforwarded(&mut self, ui: &mut egui::Ui)".into(),
        kle_opaque_transit:
            "The source submission reaches the host once. The host owns local opening, remote fetching, and address errors".into(),
        declared_effect_kind: DeclaredEffectKind::NativeExternalHost,
        semantic_evidence: vec![semantic_evidence(binding)],
    }
}
