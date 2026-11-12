use super::super::{
    DeclaredEffectKind, GenericInteractionMapping, GenericInteractionMappingEntry, fixed_source,
    reviewed_search::semantic_evidence, validation,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, LeafStatusRecord},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    structured_leaf_candidates::StructuredLeafCandidate,
};

const CANDIDATE: &str = "sha256:a88084e0dbd6d322eda9ddb1c439392294cd2c41c730af529d185f95a84a8bd8";
const ACTION: &str = "ApplyLintFixesForFiles";
const SOURCES: &[(&str, &str, &[&str])] = &[
    (
        "crates/katana-ui/src/views/panels/problems/diagnostics_renderer.rs",
        "sha256:d8dea7e8a969a49e1a2704504187f62212d7fde3d414861df3ef75bade9a41e3",
        &[
            "has_applicable_fix_for_content(",
            "&& let Some(fix_info) = &diag.fix_info",
            "if resp.clicked()",
            "fixes: vec![fix_info.clone()],",
        ],
    ),
    (
        "crates/katana-ui/src/app/action/dispatch.rs",
        "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
        &["self.handle_apply_lint_fixes_for_files(ctx, batches)"],
    ),
    (
        "crates/katana-ui/src/app/document_edit.rs",
        "sha256:cf90a422c2000a2ab320379a99f0885a39d211290e0ced3d581bebb13546a3b7",
        &["self.open_lint_fix_review(batches);"],
    ),
    (
        "crates/katana-ui/src/app/diff_review.rs",
        "sha256:ee62ac1aa16992cba03c799a510b428e6859e805523f329bc0c2ab5919b936f3",
        &["if !self.apply_diff_review_file_content(ctx, &file) {"],
    ),
];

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
        .ok_or("reviewed single diagnostic quick fix has no source candidate")?;
    let leaves = evidence.project_leafs(branches)?;
    let leaf = leaves
        .iter()
        .find(|leaf| leaf.source_candidate_fingerprint == CANDIDATE)
        .ok_or("reviewed single diagnostic quick fix has no projected leaf")?;
    let entry = mapping(leaf, candidate);
    validation::validate_identity(leaf, &entry, candidate)?;
    validation::validate_semantics(&entry)?;
    Ok(GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings: vec![entry],
    })
}

fn verify_sources(sources: &[(&str, &str, &str)]) -> Result<(), String> {
    for &(path, sha, markers) in SOURCES {
        let source = fixed_source(sources, path, sha)?;
        if !markers.iter().all(|marker| source.contains(marker)) {
            return Err(format!(
                "fixed single diagnostic quick-fix marker differs: {path}"
            ));
        }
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
        action_origin_id: format!("katana:AppAction::{ACTION}"),
        required_profile_ids: leaf.required_profile_ids.clone(),
        interaction: "accessibility_activation".into(),
        visible_path: ["Problems panel", "Visible diagnostic row", "Quick fix"].map(str::to_owned).into(),
        state_preconditions: vec![
            "The visible official diagnostic has exactly one applicable quick fix for the current document content".into(),
            "The row's Quick fix action is activated for that diagnostic".into(),
        ],
        kuc_component: "DiagnosticsList retained root and DiagnosticFixApplied event".into(),
        kle_public_show_signature:
            "KucRootBinding::show_current_unforwarded(&mut self, ui: &mut egui::Ui)".into(),
        kle_opaque_transit:
            "The diagnostic identity reaches the host once. The host owns the review, edit, undo and refresh".into(),
        declared_effect_kind: DeclaredEffectKind::NativeExternalHost,
        semantic_evidence: vec![semantic_evidence(binding)],
    }
}
