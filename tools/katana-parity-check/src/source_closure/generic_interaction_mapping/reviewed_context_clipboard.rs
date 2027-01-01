use super::super::{
    DeclaredEffectKind, GenericInteractionMapping, GenericInteractionMappingEntry, fixed_source,
    reviewed_search::semantic_evidence, validation,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, LeafStatusRecord},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    structured_leaf_candidates::StructuredLeafCandidate,
};

const CANDIDATE: &str = "sha256:b3bbdb48e8cfb73136a9450b30b245cfe7df2dbd5a9db76596094a3ba44a3aa5";
const MENU: &str = "crates/katana-ui/src/views/panels/editor/context_menu_image_ingest.rs";
const MENU_SHA256: &str = "sha256:a85f1335c7e93d2ff9081d21e428c8524859fe06a2ee60e86ce627bdc65650b3";
const HANDLER: &str = "crates/katana-ui/src/app/action/image_ingest.rs";
const HANDLER_SHA256: &str =
    "sha256:a623d80db7232f54be0a2c33eb7f98f0a995a573ffb7e35ccfebaee28b0ce32f";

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
        .ok_or("reviewed context clipboard image candidate is missing")?;
    let leafs = evidence.project_leafs(branches)?;
    let leaf = leafs
        .iter()
        .find(|leaf| leaf.source_candidate_fingerprint == CANDIDATE)
        .ok_or("reviewed context clipboard image candidate has no projected leaf")?;
    let entry = mapping(leaf, candidate);
    validation::validate_identity(leaf, &entry, candidate)?;
    validation::validate_semantics(&entry)?;
    Ok(GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings: vec![entry],
    })
}

fn verify_sources(sources: &[(&str, &str, &str)]) -> Result<(), String> {
    let menu = fixed_source(sources, MENU, MENU_SHA256)?;
    let handler = fixed_source(sources, HANDLER, HANDLER_SHA256)?;
    let menu_markers = [
        "Self::clipboard_image_button(ui, &search.command_ingest_clipboard_image).clicked()",
        "AppAction::IngestClipboardImage,",
        "ClipboardImageOps::has_image_payload()",
    ];
    if !menu_markers.iter().all(|marker| menu.contains(marker))
        || !handler.contains("fn handle_action_ingest_clipboard_image(&mut self)")
    {
        return Err("fixed context clipboard image source marker differs".into());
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
        action_origin_id: "katana:AppAction::IngestClipboardImage".into(),
        required_profile_ids: leaf.required_profile_ids.clone(),
        interaction: "context_menu".into(),
        visible_path: ["Editor", "Context menu", "Ingest", "Ingest clipboard"]
            .map(str::to_owned)
            .into(),
        state_preconditions: vec![
            "An editable file-backed document is active and Ingest is expanded".into(),
            "The current system clipboard provides a supported image payload".into(),
        ],
        kuc_component: "EguiTextCommandSurface host root context menu".into(),
        kle_public_show_signature:
            "EguiTextCommandSurfaceHostRoot::show(&mut self, ui: &mut egui::Ui)".into(),
        kle_opaque_transit:
            "The command lets the active document host read the system clipboard, publish the image asset, and insert one undoable Markdown image link".into(),
        declared_effect_kind: DeclaredEffectKind::NativeExternalHost,
        semantic_evidence: vec![semantic_evidence(binding)],
    }
}
