use super::super::{
    DeclaredEffectKind, GenericInteractionMapping, GenericInteractionMappingEntry, fixed_source,
    reviewed_search::semantic_evidence, validation,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, LeafStatusRecord},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    structured_leaf_candidates::StructuredLeafCandidate,
};

struct ReviewedRoute {
    candidate: &'static str,
    label: &'static str,
    precondition: &'static str,
}

const ROUTES: &[ReviewedRoute] = &[
    ReviewedRoute {
        candidate: "sha256:0930c9e0854c4a5355cec2d91e55ceee001ce5bab08263a38c217399a7c09f80",
        label: "Markdown command",
        precondition: "The selected Markdown command is enabled for the current document and selection",
    },
    ReviewedRoute {
        candidate: "sha256:431f855cbe705482b02dea49a1ba8ed219b6580274343cab31deb1e905a4ff00",
        label: "Inline Markdown command",
        precondition: "The active Markdown editor selection is non-empty",
    },
];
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
    let leafs = evidence.project_leafs(branches)?;
    let mappings = ROUTES
        .iter()
        .map(|route| entry_for(route, &evidence.structured.candidates, &leafs))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings,
    })
}

fn entry_for(
    route: &ReviewedRoute,
    candidates: &[StructuredLeafCandidate],
    leafs: &[LeafStatusRecord],
) -> Result<GenericInteractionMappingEntry, String> {
    let candidate = candidates
        .iter()
        .find(|candidate| candidate.identity_fingerprint == route.candidate)
        .ok_or("reviewed context Markdown authoring candidate is missing")?;
    let leaf = leafs
        .iter()
        .find(|leaf| leaf.source_candidate_fingerprint == route.candidate)
        .ok_or("reviewed context Markdown authoring candidate has no projected leaf")?;
    let entry = mapping(leaf, candidate, route);
    validation::validate_identity(leaf, &entry, candidate)?;
    validation::validate_semantics(&entry)?;
    Ok(entry)
}

fn verify_sources(sources: &[(&str, &str, &str)]) -> Result<(), String> {
    let menu = fixed_source(sources, CONTEXT_MENU, CONTEXT_MENU_SHA256)?;
    let handler = fixed_source(sources, AUTHORING, AUTHORING_SHA256)?;
    let menu_markers = [
        "MenuButtonOps::show(ui, i18n.settings.shortcuts.edit.clone(), |ui| {",
        "Self::render_inline(ui, action, has_selection);",
        "cursor_range.is_some_and(|r| r.primary.index != r.secondary.index)",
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
    route: &ReviewedRoute,
) -> GenericInteractionMappingEntry {
    let binding = &candidate.requirement_binding;
    GenericInteractionMappingEntry {
        source_candidate_fingerprint: candidate.identity_fingerprint.clone(),
        requirement_origin_span: leaf.requirement_origin.span.clone(),
        source_branch_id: binding.branch_id.clone(),
        action_origin_id: "katana:AppAction::AuthorMarkdown".into(),
        required_profile_ids: leaf.required_profile_ids.clone(),
        interaction: "context_menu".into(),
        visible_path: ["Editor", "Context menu", "Edit", route.label]
            .map(str::to_owned)
            .into(),
        state_preconditions: vec![
            "The editor context menu is open and Edit is expanded".into(),
            route.precondition.into(),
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
