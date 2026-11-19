use super::{
    DeclaredEffectKind, GenericInteractionMapping, GenericInteractionMappingEntry,
    reviewed_search::semantic_evidence, validation,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, LeafStatusRecord},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    requirement_diagnostic::{
        reviewed_popup_candidates, reviewed_tab_activation_candidates,
        reviewed_tab_drag_candidates, reviewed_tab_menu_candidates,
    },
    structured_leaf_candidates::{StructuredLeafCandidate, StructuredLeafCandidatesReport},
};
use serde::Serialize;
use std::collections::BTreeMap;

pub(super) const REVIEWED_POPUP_ROUTE_COUNT: usize = 22;

#[path = "reviewed_tab_activation_presentation.rs"]
mod tab_activation;
#[path = "reviewed_tab_drag_presentation.rs"]
mod tab_drag;
#[path = "reviewed_tab_group_presentation.rs"]
mod tab_group;

#[path = "reviewed_tab_menu_presentation.rs"]
mod tab_menu;

#[derive(Serialize)]
pub(in crate::source_closure) struct ReviewedTabPopupMapping {
    schema: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    total_source_candidates: usize,
    remaining_unmapped_candidates: usize,
    pub(super) mapping_fragment: GenericInteractionMapping,
}

pub(in crate::source_closure) fn inspect_reviewed_tab_popup(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    sources: &[(&str, &str, &str)],
) -> Result<ReviewedTabPopupMapping, String> {
    let candidates = reviewed_candidates(&evidence.structured, sources)?;
    let leafs = evidence.project_leafs(branches)?;
    let leaf_index = leafs
        .iter()
        .map(|leaf| (leaf.source_candidate_fingerprint.as_str(), leaf))
        .collect::<BTreeMap<_, _>>();
    let mappings = candidates
        .into_iter()
        .map(|candidate| {
            let leaf = leaf_index
                .get(candidate.identity_fingerprint.as_str())
                .ok_or("reviewed popup candidate is missing from the leaf projection")?;
            mapping(leaf, candidate)
        })
        .collect::<Result<Vec<_>, _>>()?;
    report(mappings, leafs.len())
}

pub(super) fn reviewed_candidates<'a>(
    report: &'a StructuredLeafCandidatesReport,
    sources: &[(&str, &str, &str)],
) -> Result<Vec<&'a StructuredLeafCandidate>, String> {
    let mut candidates = reviewed_popup_candidates(report, sources)?;
    candidates.extend(reviewed_tab_menu_candidates(report, sources)?);
    candidates.extend(reviewed_tab_activation_candidates(report, sources)?);
    candidates.extend(reviewed_tab_drag_candidates(report, sources)?);
    Ok(candidates)
}

fn report(
    mappings: Vec<GenericInteractionMappingEntry>,
    total: usize,
) -> Result<ReviewedTabPopupMapping, String> {
    let mapping_fragment = GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings,
    };
    let mapped = validation::index_entries(&mapping_fragment)?.len();
    if mapped != REVIEWED_POPUP_ROUTE_COUNT {
        return Err("reviewed tab popup mapping is incomplete".into());
    }
    Ok(ReviewedTabPopupMapping {
        schema: "kle.reviewed-tab-popup-mapping-inspection.v1",
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        total_source_candidates: total,
        remaining_unmapped_candidates: total
            .checked_sub(mapped)
            .ok_or("popup mapping exceeds source population")?,
        mapping_fragment,
    })
}

#[derive(Clone, Copy)]
struct PopupPresentation {
    interaction: &'static str,
    path: &'static [&'static str],
    label: &'static str,
    state_preconditions: &'static [&'static str],
    surface: &'static SurfaceContract,
}

struct SurfaceContract {
    component: &'static str,
    transit: &'static str,
}

impl PopupPresentation {
    fn visible_path(&self) -> Vec<String> {
        self.path
            .iter()
            .copied()
            .chain([self.label])
            .map(str::to_owned)
            .collect()
    }

    fn state_preconditions(&self) -> Vec<String> {
        self.state_preconditions
            .iter()
            .copied()
            .map(str::to_owned)
            .collect()
    }
}

fn mapping(
    leaf: &LeafStatusRecord,
    candidate: &StructuredLeafCandidate,
) -> Result<GenericInteractionMappingEntry, String> {
    let action = &candidate.route.action_variant;
    let binding = &candidate.requirement_binding;
    let (view, effect) =
        presentation(candidate).ok_or_else(|| format!("unreviewed tab action: {action}"))?;
    let entry = GenericInteractionMappingEntry {
        source_candidate_fingerprint: candidate.identity_fingerprint.clone(),
        requirement_origin_span: leaf.requirement_origin.span.clone(),
        source_branch_id: binding.branch_id.clone(),
        action_origin_id: format!("katana:AppAction::{action}"),
        required_profile_ids: leaf.required_profile_ids.clone(),
        interaction: view.interaction.into(),
        visible_path: view.visible_path(),
        state_preconditions: view.state_preconditions(),
        kuc_component: view.surface.component.into(),
        kle_public_show_signature:
            "EguiTextCommandSurfaceHostRoot::show(&mut self, ui: &mut egui::Ui)".into(),
        kle_opaque_transit: view.surface.transit.into(),
        declared_effect_kind: effect,
        semantic_evidence: vec![semantic_evidence(binding)],
    };
    validation::validate_identity(leaf, &entry, candidate)?;
    validation::validate_semantics(&entry)?;
    Ok(entry)
}

fn presentation(
    candidate: &StructuredLeafCandidate,
) -> Option<(PopupPresentation, DeclaredEffectKind)> {
    let action = &candidate.route.action_variant;
    let binding = &candidate.requirement_binding;
    let lines = (binding.span_start_line, binding.span_end_line);
    if let Some(view) = tab_menu::restore_offer(action, lines) {
        return Some((view, DeclaredEffectKind::KucRetainedUi));
    }
    tab_group::presentation(action)
        .or_else(|| tab_menu::presentation(action, &binding.source_path))
        .or_else(|| tab_activation::presentation(action, binding))
        .or_else(|| tab_drag::presentation(action, binding.span_start_line))
        .map(|view| (view, DeclaredEffectKind::InProcessHost))
}
