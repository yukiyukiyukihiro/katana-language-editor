use super::super::{
    DeclaredEffectKind, GenericInteractionMapping, GenericInteractionMappingEntry, fixed_source,
    reviewed_search::semantic_evidence, validation,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, LeafStatusRecord},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    source_action_binding::SourceActionFact,
    structured_leaf_candidates::StructuredLeafCandidate,
};

const MENU: &str = "crates/katana-ui/src/views/panels/editor/context_menu.rs";
const MENU_SHA256: &str = "sha256:e0613bd3e64035b678445cd9bad7b823040ee73ceb41892f0e983ef7852e7d5f";
const DEFINITION: &str = "crates/katana-ui/src/app_action_types.rs";
const DEFINITION_SHA256: &str =
    "sha256:aa8ba0dd7834c1040c946675d89491262bcafbd2e73756a2eca2d27d1fba78e5";
const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch.rs";
const DISPATCH_SHA256: &str =
    "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc";
const HANDLER: &str = "crates/katana-ui/src/app/document.rs";
const HANDLER_SHA256: &str =
    "sha256:8893a8dec351261e5663e331b084808afe42c207f5d389326bba0e0022b8043f";
const ACTION: &str = "SaveDocument";
const MENU_BRANCH_LINES: (usize, usize) = (19, 22);

pub(super) fn inspect(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    sources: &[(&str, &str, &str)],
) -> Result<GenericInteractionMapping, String> {
    verify_sources(sources)?;
    let candidate = exact_candidate(&evidence.structured.candidates)?;
    let leafs = evidence.project_leafs(branches)?;
    let leaf = leafs
        .iter()
        .find(|leaf| leaf.source_candidate_fingerprint == candidate.identity_fingerprint)
        .ok_or("reviewed context Save candidate has no projected leaf")?;
    let entry = mapping(leaf, candidate);
    validation::validate_identity(leaf, &entry, candidate)?;
    validation::validate_semantics(&entry)?;
    Ok(GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings: vec![entry],
    })
}

fn verify_sources(sources: &[(&str, &str, &str)]) -> Result<(), String> {
    for (path, sha256, marker) in [
        (MENU, MENU_SHA256, "*action = AppAction::SaveDocument;"),
        (DEFINITION, DEFINITION_SHA256, "    SaveDocument,"),
        (
            DISPATCH,
            DISPATCH_SHA256,
            "AppAction::SaveDocument => self.handle_save_document()",
        ),
        (
            HANDLER,
            HANDLER_SHA256,
            ".save_document(&mut self.state.document.open_documents[idx])",
        ),
    ] {
        if !fixed_source(sources, path, sha256)?.contains(marker) {
            return Err(format!("fixed context Save source marker differs: {path}"));
        }
    }
    Ok(())
}

fn exact_candidate(
    candidates: &[StructuredLeafCandidate],
) -> Result<&StructuredLeafCandidate, String> {
    let mut matching = candidates.iter().filter(|candidate| {
        let binding = &candidate.requirement_binding;
        binding.requirement_id == "context.root-order"
            && binding.source_path == MENU
            && binding.source_sha256 == MENU_SHA256
            && (binding.span_start_line, binding.span_end_line) == MENU_BRANCH_LINES
            && candidate.route.action_variant == ACTION
    });
    let candidate = matching
        .next()
        .ok_or("reviewed context Save route is missing")?;
    let route = &candidate.route;
    if matching.next().is_some()
        || !source_fact(
            &route.definition,
            DEFINITION,
            DEFINITION_SHA256,
            "55:4-55:16",
        )
        || !source_fact(&route.construction, MENU, MENU_SHA256, "20:26-20:49")
        || !source_fact(&route.dispatch, DISPATCH, DISPATCH_SHA256, "77:12-77:67")
    {
        return Err("reviewed context Save route differs from fixed source".into());
    }
    Ok(candidate)
}

fn source_fact(fact: &SourceActionFact, path: &str, sha256: &str, span: &str) -> bool {
    fact.path == path && fact.sha256 == sha256 && fact.span == format!("katana:{path}:{span}")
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
        action_origin_id: "katana:AppAction::SaveDocument".into(),
        required_profile_ids: leaf.required_profile_ids.clone(),
        interaction: "context_menu".into(),
        visible_path: vec!["Editor".into(), "Context menu".into(), "Save".into()],
        state_preconditions: vec![
            "The editor context menu is open for an editable file-backed document".into(),
            "The active document has pending changes".into(),
        ],
        kuc_component: "EguiTextCommandSurface host root context menu".into(),
        kle_public_show_signature:
            "EguiTextCommandSurfaceHostRoot::show(&mut self, ui: &mut egui::Ui)".into(),
        kle_opaque_transit: "The opaque context-menu result reaches the active KLE file owner once and saves the edited content".into(),
        declared_effect_kind: DeclaredEffectKind::InProcessHost,
        semantic_evidence: vec![semantic_evidence(binding)],
    }
}
