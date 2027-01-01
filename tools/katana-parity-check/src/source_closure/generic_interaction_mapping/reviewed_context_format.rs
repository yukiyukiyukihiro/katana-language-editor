use super::super::{
    DeclaredEffectKind, GenericInteractionMapping, GenericInteractionMappingEntry, fixed_source,
    reviewed_search::semantic_evidence, validation,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, LeafStatusRecord},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    structured_leaf_candidates::StructuredLeafCandidate,
};

const CANDIDATES: &[&str] = &[
    "sha256:1b463d11d6a13a1eb96c68b991296078114c17c5a92edd990fe43e06ef96832c",
    "sha256:5cfde52f6fd62d919dd469c14bd02eba11b981c6da08202f248b1eb605a67082",
];
const MENU: &str = "crates/katana-ui/src/views/panels/editor/context_menu.rs";
const MENU_SHA256: &str = "sha256:e0613bd3e64035b678445cd9bad7b823040ee73ceb41892f0e983ef7852e7d5f";
const HANDLER: &str = "crates/katana-ui/src/app/action/process_markdown_formatting.rs";
const HANDLER_SHA256: &str =
    "sha256:eb27ca34b6366b106c3ba69a63bffbcde0c8ec91de658b209d81711a9c82ad89";

pub(super) fn inspect(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    sources: &[(&str, &str, &str)],
) -> Result<GenericInteractionMapping, String> {
    verify_sources(sources)?;
    let leafs = evidence.project_leafs(branches)?;
    let mappings = CANDIDATES
        .iter()
        .map(|fingerprint| entry_for(fingerprint, &evidence.structured.candidates, &leafs))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings,
    })
}

fn entry_for(
    fingerprint: &str,
    candidates: &[StructuredLeafCandidate],
    leafs: &[LeafStatusRecord],
) -> Result<GenericInteractionMappingEntry, String> {
    let candidate = candidates
        .iter()
        .find(|candidate| candidate.identity_fingerprint == fingerprint)
        .ok_or("reviewed context Format candidate is missing")?;
    let leaf = leafs
        .iter()
        .find(|leaf| leaf.source_candidate_fingerprint == fingerprint)
        .ok_or("reviewed context Format candidate has no projected leaf")?;
    let entry = mapping(leaf, candidate);
    validation::validate_identity(leaf, &entry, candidate)?;
    validation::validate_semantics(&entry)?;
    Ok(entry)
}

fn verify_sources(sources: &[(&str, &str, &str)]) -> Result<(), String> {
    let menu = fixed_source(sources, MENU, MENU_SHA256)?;
    let handler = fixed_source(sources, HANDLER, HANDLER_SHA256)?;
    let menu_markers = [
        "Self::should_offer_markdown_format(path, editable)",
        "*action = AppAction::FormatMarkdownFile(path.to_path_buf());",
        r#"extension.eq_ignore_ascii_case("md")"#,
        r#"extension.eq_ignore_ascii_case("markdown")"#,
    ];
    let handler_markers = [
        "self.format_markdown_files(ctx, vec![path])",
        "self.save_formatted_content(ctx, path, outcome.content)?;",
    ];
    if !menu_markers.iter().all(|marker| menu.contains(marker))
        || !handler_markers
            .iter()
            .all(|marker| handler.contains(marker))
    {
        return Err("fixed context Format source marker differs".into());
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
        action_origin_id: "katana:AppAction::FormatMarkdownFile".into(),
        required_profile_ids: leaf.required_profile_ids.clone(),
        interaction: "context_menu".into(),
        visible_path: ["Editor", "Context menu", "Format"].map(str::to_owned).into(),
        state_preconditions: vec![
            "The active document is an editable Markdown file".into(),
            "The editor context menu is open and exposes Format".into(),
        ],
        kuc_component: "EguiTextCommandSurface host root context menu".into(),
        kle_public_show_signature:
            "EguiTextCommandSurfaceHostRoot::show(&mut self, ui: &mut egui::Ui)".into(),
        kle_opaque_transit:
            "The selected command reaches the active file owner and commits changed Markdown with one undo entry".into(),
        declared_effect_kind: DeclaredEffectKind::InProcessHost,
        semantic_evidence: vec![semantic_evidence(binding)],
    }
}
