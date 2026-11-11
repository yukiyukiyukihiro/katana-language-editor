use std::collections::BTreeMap;

use super::super::super::super::scan_state::ScanState;
use super::super::super::facts::{
    construction_facts, dispatch_fact, index_definitions, unresolved_construction,
};
use super::super::super::types::{
    IndexedConstruction, IndexedDefinition, IndexedDispatch, SourceActionUnresolved,
};

pub(super) struct Index {
    pub(super) definitions: BTreeMap<String, Result<IndexedDefinition, String>>,
    pub(super) constructions: Vec<IndexedConstruction>,
    pub(super) dispatches: Vec<IndexedDispatch>,
    pub(super) unresolved: Vec<SourceActionUnresolved>,
}

impl Index {
    pub(super) fn build(state: &ScanState, source_files: &BTreeMap<String, String>) -> Self {
        let definitions = index_definitions(&state.action_definitions, source_files);
        let (constructions, mut unresolved) = constructions(state, &definitions, source_files);
        let dispatches = dispatches(state, source_files, &mut unresolved);
        Self {
            definitions,
            constructions,
            dispatches,
            unresolved,
        }
    }
}

fn constructions(
    state: &ScanState,
    definitions: &BTreeMap<String, Result<IndexedDefinition, String>>,
    source_files: &BTreeMap<String, String>,
) -> (Vec<IndexedConstruction>, Vec<SourceActionUnresolved>) {
    let mut facts = Vec::new();
    let mut unresolved = Vec::new();
    for construction in &state.action_constructions {
        match construction_facts(construction, definitions, source_files) {
            Ok(fact) => facts.push(fact),
            Err(reason) => unresolved.push(unresolved_construction(construction, &reason)),
        }
    }
    (facts, unresolved)
}

fn dispatches(
    state: &ScanState,
    source_files: &BTreeMap<String, String>,
    unresolved: &mut Vec<SourceActionUnresolved>,
) -> Vec<IndexedDispatch> {
    let mut dispatches = Vec::new();
    for arm in &state.dispatch_arms {
        match dispatch_fact(arm, source_files) {
            Ok(fact) => dispatches.push(fact),
            Err(reason) => unresolved.push(SourceActionUnresolved {
                kind: "unresolved_dispatch_arm".into(),
                source_edge_kind: None,
                source_edge_detail: None,
                source_edge_resolution: None,
                action_variant: Some(arm.action_variant.clone()),
                path: arm.file.clone(),
                span: Some(arm.arm_span.clone()),
                reason,
            }),
        }
    }
    dispatches
}
