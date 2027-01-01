use std::collections::BTreeMap;

use serde::Serialize;

use super::{
    DeclaredEffectKind, GenericInteractionMapping, GenericInteractionMappingEntry, fixed_source,
    reviewed_search::semantic_evidence, validation,
};
use crate::source_closure::{
    artifact_model::{
        ActionOriginsArtifact, BranchCatalogArtifact, BranchRecord, LeafStatusRecord,
    },
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    fingerprint::sha256_hex,
    requirement_binding::RequirementBindingResult,
    source_action_binding::SourceActionFact,
    structured_leaf_candidates::StructuredLeafCandidate,
};

#[path = "reviewed_text_edit_image_routes.rs"]
mod image_routes;
#[path = "reviewed_text_edit_source.rs"]
mod source;
pub(in crate::source_closure) use source::matches_reviewed_host_update;

const ACTION: &str = "UpdateBuffer";
const ORIGIN: &str = "katana:AppAction::UpdateBuffer";
pub(super) const STAGED_SHOW_DECLARATION: &str = "BoundInputSession::<P>::show_current_unforwarded(&mut self, ui: &mut egui::Ui) -> Result<StageUnforwardedInput<P>, StageError>";

#[cfg(test)]
#[path = "source_declaration_tests.rs"]
mod source_declaration_tests;

pub(super) fn verify_update_sources(
    actions: &ActionOriginsArtifact,
    sources: &[(&str, &str, &str)],
) -> Result<(), String> {
    source::verify_action_origins(actions)?;
    source::verify_action_sources(sources)
}

struct TextInputMode {
    requirement: &'static str,
    interaction: &'static str,
    condition: &'static str,
    component: &'static str,
}

const TEXT: TextInputMode = TextInputMode {
    requirement: "text.editable",
    interaction: "text_input",
    condition: "Text input changes the buffer without a clipboard image interception",
    component: "EguiTextCommandSurface editor text input",
};
const IME: TextInputMode = TextInputMode {
    requirement: "text.ime-commit",
    interaction: "ime_commit",
    condition: "The focused editor owns IME input and accepts a nonempty commit with a final caret",
    component: "EguiTextCommandSurface editor IME commit",
};

#[derive(Serialize)]
pub(in crate::source_closure) struct ReviewedTextEditMapping {
    schema: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    total_source_candidates: usize,
    remaining_unmapped_candidates: usize,
    pub(super) mapping_fragment: GenericInteractionMapping,
    image_routes_outside_text_update: Vec<image_routes::ReviewedImageRoute>,
}

pub(in crate::source_closure) fn inspect_reviewed_text_edit(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    actions: &ActionOriginsArtifact,
    sources: &[(&str, &str, &str)],
) -> Result<ReviewedTextEditMapping, String> {
    RequirementBindingResult::ensure_same_root(&branches.root, &actions.root)?;
    source::verify_action_origins(actions)?;
    source::verify_action_sources(sources)?;
    let (mappings, total) = collect_mappings(evidence, branches, &TEXT)?;
    let image_routes = image_routes::inspect(&evidence.structured.candidates, sources)?;
    inspection(mappings, total, image_routes)
}

pub(super) fn inspect_ime_commit(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
) -> Result<GenericInteractionMapping, String> {
    let (mappings, _) = collect_mappings(evidence, branches, &IME)?;
    let fragment = GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings,
    };
    if validation::index_entries(&fragment)?.len() != source::BRANCHES.len() {
        return Err("reviewed IME commit branch population is incomplete".into());
    }
    Ok(fragment)
}

fn collect_mappings(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    mode: &TextInputMode,
) -> Result<(Vec<GenericInteractionMappingEntry>, usize), String> {
    let projected = evidence.project_leafs(branches)?;
    let leafs = projected
        .iter()
        .map(|leaf| (leaf.source_candidate_fingerprint.as_str(), leaf))
        .collect::<BTreeMap<_, _>>();
    let mut mappings = Vec::new();
    for candidate in &evidence.structured.candidates {
        if candidate.requirement_binding.requirement_id != mode.requirement
            || candidate.route.action_variant != ACTION
        {
            continue;
        }
        source::verify_candidate(candidate, &branches.branches)?;
        let leaf = leafs
            .get(candidate.identity_fingerprint.as_str())
            .ok_or("reviewed text edit candidate has no projected leaf")?;
        mappings.push(mapping_entry(leaf, candidate, mode)?);
    }
    Ok((mappings, leafs.len()))
}

fn inspection(
    mappings: Vec<GenericInteractionMappingEntry>,
    total: usize,
    image_routes: Vec<image_routes::ReviewedImageRoute>,
) -> Result<ReviewedTextEditMapping, String> {
    let mapping_fragment = GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings,
    };
    let count = validation::index_entries(&mapping_fragment)?.len();
    if count != source::BRANCHES.len() {
        return Err("reviewed text edit branch population is incomplete".into());
    }
    Ok(ReviewedTextEditMapping {
        schema: "kle.reviewed-text-edit-mapping-inspection.v2",
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        total_source_candidates: total,
        remaining_unmapped_candidates: total
            .checked_sub(count)
            .ok_or("text edit fragment exceeds source candidate count")?,
        mapping_fragment,
        image_routes_outside_text_update: image_routes,
    })
}

fn mapping_entry(
    leaf: &LeafStatusRecord,
    candidate: &StructuredLeafCandidate,
    mode: &TextInputMode,
) -> Result<GenericInteractionMappingEntry, String> {
    let binding = &candidate.requirement_binding;
    let entry = GenericInteractionMappingEntry {
        source_candidate_fingerprint: leaf.source_candidate_fingerprint.clone(),
        requirement_origin_span: leaf.requirement_origin.span.clone(),
        source_branch_id: binding.branch_id.clone(),
        action_origin_id: ORIGIN.into(),
        required_profile_ids: leaf.required_profile_ids.clone(),
        interaction: mode.interaction.into(),
        visible_path: vec!["Editor".into(), "Document text".into()],
        state_preconditions: vec!["Editable non-reference document".into(), mode.condition.into()],
        kuc_component: mode.component.into(),
        /* WHY: 宣言の対応付けであり、実際の呼出しや配送の成功証拠ではない。 */
        kle_public_show_signature: STAGED_SHOW_DECLARATION.into(),
        kle_opaque_transit: "The staged input crosses the opaque root batch; egui::Context selects the final pass, then the host binds it, forwards it, and completes the document update".into(),
        declared_effect_kind: DeclaredEffectKind::InProcessHost,
        semantic_evidence: vec![semantic_evidence(binding)],
    };
    validation::validate_identity(leaf, &entry, candidate)?;
    validation::validate_semantics(&entry)?;
    Ok(entry)
}
