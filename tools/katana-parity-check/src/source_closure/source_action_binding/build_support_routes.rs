use std::collections::BTreeSet;

use super::super::super::super::requirement_binding::RequirementBindingResult;
use super::super::super::routes::ConstructionRoutes;
use super::super::super::types::{SourceActionRouteCandidate, SourceActionUnresolved};
use super::facts::Index;

pub(super) fn join(
    indexed: &Index,
    requirements: &RequirementBindingResult,
) -> (
    Vec<SourceActionRouteCandidate>,
    Vec<SourceActionUnresolved>,
    BTreeSet<String>,
) {
    let mut candidates = Vec::new();
    let mut unresolved = Vec::new();
    let mut matched = BTreeSet::new();
    for construction in &indexed.constructions {
        append_route(
            construction,
            indexed,
            requirements,
            &mut candidates,
            &mut unresolved,
            &mut matched,
        );
    }
    (candidates, unresolved, matched)
}

fn append_route(
    construction: &super::super::super::types::IndexedConstruction,
    indexed: &Index,
    requirements: &RequirementBindingResult,
    candidates: &mut Vec<SourceActionRouteCandidate>,
    unresolved: &mut Vec<SourceActionUnresolved>,
    matched: &mut BTreeSet<String>,
) {
    let routes = ConstructionRoutes::build(
        construction,
        indexed.definitions.get(&construction.variant),
        &indexed.dispatches,
        requirements,
    );
    matched.extend(
        routes
            .candidates
            .iter()
            .flat_map(|candidate| candidate.requirement_binding_ids.iter().cloned()),
    );
    candidates.extend(routes.candidates);
    unresolved.extend(routes.unresolved);
}

pub(super) fn append_unconstructed_dispatches(
    indexed: &Index,
    constructed: &BTreeSet<String>,
    unresolved: &mut Vec<SourceActionUnresolved>,
) {
    append_unconstructed_dispatches_inner(indexed, constructed, unresolved);
}

fn append_unconstructed_dispatches_inner(
    indexed: &Index,
    constructed: &BTreeSet<String>,
    unresolved: &mut Vec<SourceActionUnresolved>,
) {
    unresolved.extend(
        indexed
            .dispatches
            .iter()
            .filter(|dispatch| !constructed.contains(&dispatch.action_variant))
            .map(|dispatch| SourceActionUnresolved {
                kind: "dispatch_without_construction".into(),
                source_edge_kind: None,
                source_edge_detail: None,
                source_edge_resolution: None,
                action_variant: Some(dispatch.action_variant.clone()),
                path: dispatch.path.clone(),
                span: Some(dispatch.span.clone()),
                reason: "explicit dispatch arm has no construction fact".into(),
            }),
    );
}
