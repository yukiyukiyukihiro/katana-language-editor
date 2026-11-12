use super::super::{
    DeclaredEffectKind, GenericInteractionMapping, GenericInteractionMappingEntry, fixed_source,
    reviewed_search::semantic_evidence, validation,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, LeafStatusRecord},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    structured_leaf_candidates::StructuredLeafCandidate,
};

const CANDIDATE: &str = "sha256:0930c9e0854c4a5355cec2d91e55ceee001ce5bab08263a38c217399a7c09f80";
const CONTEXT_MENU: &str = "crates/katana-ui/src/views/panels/editor/context_menu.rs";
const CONTEXT_MENU_SHA256: &str =
    "sha256:e0613bd3e64035b678445cd9bad7b823040ee73ceb41892f0e983ef7852e7d5f";
const AUTHORING: &str = "crates/katana-ui/src/app/action/process_authoring.rs";
const AUTHORING_SHA256: &str =
    "sha256:5fde9b2d61fe637f80f8d4ac94b189df211b8bb5abe46d505fefd782cbf43642";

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
        .ok_or("reviewed context Markdown authoring candidate is missing")?;
    let leafs = evidence.project_leafs(branches)?;
    let leaf = leafs
        .iter()
        .find(|leaf| leaf.source_candidate_fingerprint == CANDIDATE)
        .ok_or("reviewed context Markdown authoring candidate has no projected leaf")?;
    let entry = mapping(leaf, candidate);
    validation::validate_identity(leaf, &entry, candidate)?;
    validation::validate_semantics(&entry)?;
    Ok(GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings: vec![entry],
    })
}

fn verify_sources(sources: &[(&str, &str, &str)]) -> Result<(), String> {
    let menu = fixed_source(sources, CONTEXT_MENU, CONTEXT_MENU_SHA256)?;
    let handler = fixed_source(sources, AUTHORING, AUTHORING_SHA256)?;
    let menu_markers = [
        "MenuButtonOps::show(ui, i18n.settings.shortcuts.edit.clone(), |ui| {",
        "Self::close_after_action(ui, action, AppAction::AuthorMarkdown(op));",
    ];
    if !menu_markers.iter().all(|marker| menu.contains(marker))
        || !handler.contains("fn handle_action_author_markdown(&mut self, op: MarkdownAuthoringOp)")
    {
        return Err("fixed context Markdown authoring source marker differs".into());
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
        action_origin_id: "katana:AppAction::AuthorMarkdown".into(),
        required_profile_ids: leaf.required_profile_ids.clone(),
        interaction: "context_menu".into(),
        visible_path: ["Editor", "Context menu", "Edit", "Markdown command"]
            .map(str::to_owned)
            .into(),
        state_preconditions: vec![
            "The editor context menu is open and Edit is expanded".into(),
            "The selected Markdown command is enabled for the current document and selection".into(),
        ],
        kuc_component: "EguiTextCommandSurface host root context menu".into(),
        kle_public_show_signature:
            "EguiTextCommandSurfaceHostRoot::show(&mut self, ui: &mut egui::Ui)".into(),
        kle_opaque_transit:
            "The selected command ID reaches the active document editor and creates one undoable Markdown edit".into(),
        declared_effect_kind: DeclaredEffectKind::InProcessHost,
        semantic_evidence: vec![semantic_evidence(binding)],
    }
}
