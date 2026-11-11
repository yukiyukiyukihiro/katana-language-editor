use super::{
    DeclaredEffectKind, GenericInteractionMapping, GenericInteractionMappingEntry,
    reviewed_search::semantic_evidence, validation,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, LeafStatusRecord},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    requirement_diagnostic::reviewed_popup_candidates,
    structured_leaf_candidates::StructuredLeafCandidate,
};
use serde::Serialize;
use std::collections::BTreeMap;

const REVIEWED_POPUP_ROUTE_COUNT: usize = 3;

#[derive(Serialize)]
pub(in crate::source_closure) struct ReviewedTabPopupMapping {
    schema: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    total_source_candidates: usize,
    remaining_unmapped_candidates: usize,
    mapping_fragment: GenericInteractionMapping,
}

pub(in crate::source_closure) fn inspect_reviewed_tab_popup(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    sources: &[(&str, &str, &str)],
) -> Result<ReviewedTabPopupMapping, String> {
    let candidates = reviewed_popup_candidates(&evidence.structured, sources)?;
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

struct PopupPresentation {
    interaction: &'static str,
    label: &'static str,
    state_preconditions: &'static [&'static str],
}

fn presentation(action: &str) -> Result<PopupPresentation, String> {
    match action {
        "RenameTabGroup" => Ok(PopupPresentation {
            interaction: "text_input",
            label: "Group name",
            state_preconditions: &[
                "Open tab-group menu",
                "Rename is offered and the group name changes",
            ],
        }),
        "RecolorTabGroup" => Ok(PopupPresentation {
            interaction: "context_menu",
            label: "Color swatch",
            state_preconditions: &[
                "Open tab-group menu",
                "The offered swatch changes the group color",
            ],
        }),
        "CloseTabGroup" => Ok(PopupPresentation {
            interaction: "context_menu",
            label: "Close Group",
            state_preconditions: &[
                "Open tab-group menu with an open group member",
                "Close removes the group and its open members, and records them for restore",
            ],
        }),
        _ => Err(format!("unreviewed tab popup action: {action}")),
    }
}

fn mapping(
    leaf: &LeafStatusRecord,
    candidate: &StructuredLeafCandidate,
) -> Result<GenericInteractionMappingEntry, String> {
    let action = &candidate.route.action_variant;
    let view = presentation(action)?;
    let binding = &candidate.requirement_binding;
    let entry = GenericInteractionMappingEntry {
        source_candidate_fingerprint: candidate.identity_fingerprint.clone(),
        requirement_origin_span: leaf.requirement_origin.span.clone(),
        source_branch_id: binding.branch_id.clone(),
        action_origin_id: format!("katana:AppAction::{action}"),
        required_profile_ids: leaf.required_profile_ids.clone(),
        interaction: view.interaction.into(),
        visible_path: ["Tabs", "Tab group", "Group menu", view.label].map(str::to_owned).into(),
        state_preconditions: view.state_preconditions.iter().map(|text| (*text).into()).collect(),
        kuc_component: "EguiTextCommandSurface tab-strip group menu".into(),
        kle_public_show_signature: "EguiTextCommandSurfaceHostRoot::show(&mut self, ui: &mut egui::Ui)".into(),
        kle_opaque_transit: "The tab-strip lease forwards an opaque group proposal to the workspace host; its next update applies and saves the group change".into(),
        declared_effect_kind: DeclaredEffectKind::InProcessHost,
        semantic_evidence: vec![semantic_evidence(binding)],
    };
    validation::validate_identity(leaf, &entry, candidate)?;
    validation::validate_semantics(&entry)?;
    Ok(entry)
}
