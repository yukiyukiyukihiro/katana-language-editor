use super::{
    DeclaredEffectKind, GenericInteractionMapping, GenericInteractionMappingEntry,
    reviewed_search::semantic_evidence, validation,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, LeafStatusRecord},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    requirement_diagnostic::{reviewed_popup_candidates, reviewed_tab_menu_candidates},
    structured_leaf_candidates::StructuredLeafCandidate,
};
use serde::Serialize;
use std::collections::BTreeMap;

const REVIEWED_POPUP_ROUTE_COUNT: usize = 11;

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
    mapping_fragment: GenericInteractionMapping,
}

pub(in crate::source_closure) fn inspect_reviewed_tab_popup(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    sources: &[(&str, &str, &str)],
) -> Result<ReviewedTabPopupMapping, String> {
    let mut candidates = reviewed_popup_candidates(&evidence.structured, sources)?;
    candidates.extend(reviewed_tab_menu_candidates(&evidence.structured, sources)?);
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

const GROUP_SURFACE: SurfaceContract = SurfaceContract {
    component: "EguiTextCommandSurface tab-strip group menu",
    transit: "The tab-strip lease forwards an opaque group proposal to the workspace host; its next update applies and saves the group change",
};

const GROUP_MENU: &[&str] = &["Tabs", "Tab group", "Group menu"];

const GROUP_PRESENTATIONS: &[(&str, PopupPresentation)] = &[
    (
        "RenameTabGroup",
        PopupPresentation {
            interaction: "text_input",
            path: GROUP_MENU,
            surface: &GROUP_SURFACE,
            label: "Group name",
            state_preconditions: &[
                "Open tab-group menu",
                "Rename is offered and the group name changes",
            ],
        },
    ),
    (
        "RecolorTabGroup",
        PopupPresentation {
            interaction: "context_menu",
            path: GROUP_MENU,
            surface: &GROUP_SURFACE,
            label: "Color swatch",
            state_preconditions: &[
                "Open tab-group menu",
                "The offered swatch changes the group color",
            ],
        },
    ),
    (
        "CloseTabGroup",
        PopupPresentation {
            interaction: "context_menu",
            path: GROUP_MENU,
            surface: &GROUP_SURFACE,
            label: "Close Group",
            state_preconditions: &[
                "Open tab-group menu with an open group member",
                "Close removes the group and its open members, and records them for restore",
            ],
        },
    ),
];

fn group_presentation(action: &str) -> Option<PopupPresentation> {
    GROUP_PRESENTATIONS
        .iter()
        .find_map(|(name, view)| (*name == action).then_some(*view))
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
    let view = group_presentation(action)
        .or_else(|| tab_menu::presentation(action, &binding.source_path))
        .ok_or_else(|| format!("unreviewed tab action: {action}"))?;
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
        declared_effect_kind: DeclaredEffectKind::InProcessHost,
        semantic_evidence: vec![semantic_evidence(binding)],
    };
    validation::validate_identity(leaf, &entry, candidate)?;
    validation::validate_semantics(&entry)?;
    Ok(entry)
}
