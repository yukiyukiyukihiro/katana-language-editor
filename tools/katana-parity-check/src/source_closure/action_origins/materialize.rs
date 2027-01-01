use std::collections::BTreeMap;

use super::super::model::{ActionOriginsArtifact, ManifestRoot};
use super::super::scan_state::ScanState;
use super::facts;

#[path = "materialize_actions.rs"]
mod materialize_actions;
#[path = "materialize_constructions.rs"]
mod materialize_constructions;

pub(super) fn materialize(root: ManifestRoot, state: &ScanState) -> ActionOriginsArtifact {
    let definitions = sorted_definitions(state);
    let constructions = sorted_constructions(state);
    let definitions_by_action = index_definitions(definitions);
    let (construction_sites, input_candidate_routes, mut unresolved) =
        materialize_constructions::index_constructions(&constructions, &definitions_by_action);
    let actions = materialize_actions::build_actions(
        &definitions_by_action,
        construction_sites,
        input_candidate_routes,
        state,
        &mut unresolved,
    );
    unresolved.extend(
        state
            .dispatch_fallthroughs
            .iter()
            .map(facts::dispatch_fallthrough_fact),
    );
    unresolved.sort();
    unresolved.dedup();
    ActionOriginsArtifact {
        root,
        actions,
        unresolved_action_origins: unresolved,
    }
}

fn sorted_definitions(state: &ScanState) -> Vec<super::super::scan_state::ActionDefinition> {
    let mut definitions = state.action_definitions.clone();
    definitions.sort_by(facts::definition_order);
    definitions
}

fn sorted_constructions(state: &ScanState) -> Vec<super::super::scan_state::ActionConstruction> {
    let mut constructions = state.action_constructions.clone();
    constructions.sort_by(facts::construction_order);
    constructions
}

fn index_definitions(
    definitions: Vec<super::super::scan_state::ActionDefinition>,
) -> BTreeMap<String, Vec<super::super::scan_state::ActionDefinition>> {
    let mut indexed = BTreeMap::new();
    for definition in definitions {
        indexed
            .entry(facts::action_id(&definition.variant))
            .or_insert_with(Vec::new)
            .push(definition);
    }
    indexed
}
