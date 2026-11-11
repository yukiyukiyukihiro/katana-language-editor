use std::collections::BTreeMap;

use super::super::super::scan_state::{ActionConstruction, ActionDefinition};
use super::super::facts;

type ConstructionIndexes = (
    BTreeMap<String, Vec<String>>,
    BTreeMap<String, Vec<String>>,
    Vec<String>,
);

pub(super) fn index_constructions(
    constructions: &[ActionConstruction],
    definitions: &BTreeMap<String, Vec<ActionDefinition>>,
) -> ConstructionIndexes {
    let mut sites = BTreeMap::new();
    let mut routes = BTreeMap::new();
    let mut unresolved = Vec::new();
    for construction in constructions {
        index_construction(
            construction,
            definitions,
            &mut sites,
            &mut routes,
            &mut unresolved,
        );
    }
    (sites, routes, unresolved)
}

fn index_construction(
    construction: &ActionConstruction,
    definitions: &BTreeMap<String, Vec<ActionDefinition>>,
    sites: &mut BTreeMap<String, Vec<String>>,
    routes: &mut BTreeMap<String, Vec<String>>,
    unresolved: &mut Vec<String>,
) {
    let Some(variant) = construction.variant.as_deref() else {
        record_unresolved_construction(
            construction,
            "construction does not identify an AppAction variant",
            unresolved,
        );
        return;
    };
    let id = facts::action_id(variant);
    let definition_count = definitions.get(&id).map_or(0, Vec::len);
    if let Some(reason) = construction_reason(construction, definition_count) {
        record_unresolved_construction(construction, reason, unresolved);
        return;
    }
    sites
        .entry(id.clone())
        .or_default()
        .push(facts::site_text(construction));
    routes
        .entry(id)
        .or_default()
        .extend(facts::input_candidate_facts(construction));
}

fn record_unresolved_construction(
    construction: &ActionConstruction,
    reason: &str,
    unresolved: &mut Vec<String>,
) {
    unresolved.extend(facts::unresolved_input_candidate_facts(
        construction,
        reason,
    ));
    unresolved.push(facts::unresolved_site(construction, reason));
}

fn construction_reason(construction: &ActionConstruction, definition_count: usize) -> Option<&str> {
    if construction.enum_name != "AppAction" {
        return Some(
            construction
                .unresolved_reason
                .as_deref()
                .unwrap_or("construction enum path is not AppAction"),
        );
    }
    if let Some(reason) = construction.unresolved_reason.as_deref() {
        return Some(reason);
    }
    match definition_count {
        0 => Some("direct construction has no indexed AppAction variant definition"),
        1 => None,
        _ => Some("direct construction has ambiguous indexed AppAction variant definitions"),
    }
}
