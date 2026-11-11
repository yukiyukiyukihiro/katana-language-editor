use std::collections::BTreeMap;

use super::super::super::model::ActionOrigin;
use super::super::super::scan_state::{ActionDefinition, ScanState};
use super::super::{facts, routes};

pub(super) fn build_actions(
    definitions: &BTreeMap<String, Vec<ActionDefinition>>,
    mut sites: BTreeMap<String, Vec<String>>,
    mut candidate_routes: BTreeMap<String, Vec<String>>,
    state: &ScanState,
    unresolved: &mut Vec<String>,
) -> Vec<ActionOrigin> {
    let mut actions = Vec::new();
    for (id, definitions) in definitions {
        if let Some(action) = build_action(
            id,
            definitions,
            &mut sites,
            &mut candidate_routes,
            state,
            unresolved,
        ) {
            actions.push(action);
        }
    }
    actions.sort_by(|left, right| left.action_id.cmp(&right.action_id));
    actions
}

fn build_action(
    id: &str,
    definitions: &[ActionDefinition],
    sites: &mut BTreeMap<String, Vec<String>>,
    candidate_routes: &mut BTreeMap<String, Vec<String>>,
    state: &ScanState,
    unresolved: &mut Vec<String>,
) -> Option<ActionOrigin> {
    if definitions.len() != 1 {
        unresolved.push(format!(
            "{id}: ambiguous indexed AppAction variant definitions at {}",
            definitions
                .iter()
                .map(facts::definition_text)
                .collect::<Vec<_>>()
                .join(", ")
        ));
        return None;
    }
    Some(build_unique_action(
        id,
        &definitions[0],
        sites,
        candidate_routes,
        state,
        unresolved,
    ))
}

fn build_unique_action(
    id: &str,
    definition: &ActionDefinition,
    sites: &mut BTreeMap<String, Vec<String>>,
    candidate_routes: &mut BTreeMap<String, Vec<String>>,
    state: &ScanState,
    unresolved: &mut Vec<String>,
) -> ActionOrigin {
    let construction_sites = sites.remove(id).unwrap_or_default();
    let forward_route = build_forward_routes(id, candidate_routes, state, unresolved);
    unresolved.push(format!(
        "{id}: action origin, dispatch, handler, and final host effect are unproven; definition {}; constructions [{}]",
        facts::definition_text(definition),
        construction_sites.join(", ")
    ));
    ActionOrigin {
        action_id: id.to_string(),
        definition_span: facts::definition_text(definition),
        construction_sites,
        origin_classification: "unresolved".to_string(),
        active_profile_ids: vec![],
        origin_input: None,
        forward_route,
        kle_leafs: vec![],
        fingerprint: String::new(),
        predecessor_actions: None,
        state_span: None,
        no_renderer_or_shortcut_rationale: None,
    }
}

fn build_forward_routes(
    id: &str,
    candidate_routes: &mut BTreeMap<String, Vec<String>>,
    state: &ScanState,
    unresolved: &mut Vec<String>,
) -> Vec<String> {
    let mut forward_route = state
        .dispatch_arms
        .iter()
        .filter(|arm| format!("AppAction::{}", arm.action_variant) == id)
        .map(|arm| routes::dispatch_route_fact(arm, state))
        .collect::<Vec<_>>();
    forward_route.sort();
    if let Some(mut candidates) = candidate_routes.remove(id) {
        candidates.sort();
        forward_route.extend(candidates);
    }
    collect_unresolved_routes(&forward_route, unresolved);
    forward_route
}

fn collect_unresolved_routes(forward_route: &[String], unresolved: &mut Vec<String>) {
    unresolved.extend(
        forward_route
            .iter()
            .filter_map(facts::unresolved_route_fact),
    );
    unresolved.extend(
        forward_route
            .iter()
            .filter(|route| {
                route.starts_with("input_origin_candidate") && !route.contains("unresolved=none")
            })
            .cloned(),
    );
}
