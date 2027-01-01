use std::collections::BTreeSet;

use super::pins;
use crate::source_closure::{
    requirement_binding::RequirementBinding,
    source_action_binding::{
        SourceActionBindingReport, SourceActionFact, SourceActionRouteCandidate,
    },
    structured_leaf_candidates::{StructuredLeafCandidate, StructuredLeafCandidatesReport},
};

pub(super) fn reviewed_route(
    t3: &SourceActionBindingReport,
    bindings: &[&RequirementBinding],
) -> Result<SourceActionRouteCandidate, String> {
    let route = pinned_route(bindings);
    let expected = route_bytes(&route)?;
    let mut found = t3
        .candidates
        .iter()
        .filter(|item| same_emitter(item, &route));
    let actual = found
        .next()
        .ok_or("reviewed dirty-refresh parent T3 route is missing")?;
    if found.next().is_some() || route_bytes(actual)? != expected {
        return Err("reviewed dirty-refresh complete parent T3 route differs".into());
    }
    Ok(route)
}

fn pinned_route(bindings: &[&RequirementBinding]) -> SourceActionRouteCandidate {
    let [definition, construction, dispatch, dispatch_variant_pattern] =
        pins::ROUTE_FACTS.map(|(path, sha256, span)| SourceActionFact {
            path: path.into(),
            sha256: sha256.into(),
            span: span.into(),
        });
    SourceActionRouteCandidate {
        action_variant: "UpdateBuffer".into(),
        definition,
        construction,
        dispatch,
        dispatch_variant_pattern,
        requirement_binding_ids: bindings
            .iter()
            .map(|b| SourceActionBindingReport::binding_id(b))
            .collect(),
        branch_span_precision: "line_level_only; same_line_nesting_not_proven".into(),
    }
}

pub(super) fn reviewed_candidates<'a>(
    structured: &'a StructuredLeafCandidatesReport,
    route: &SourceActionRouteCandidate,
    bindings: &[&RequirementBinding],
) -> Result<Vec<&'a StructuredLeafCandidate>, String> {
    let expected_route = route_bytes(route)?;
    let found = emitter_candidates(structured, route)?;
    for binding in bindings {
        let derived = StructuredLeafCandidate::derive((**binding).clone(), route.clone())?;
        let actual = found
            .iter()
            .find(|c| c.identity_fingerprint == derived.identity_fingerprint)
            .ok_or("reviewed dirty-refresh parent candidate ID differs or is missing")?;
        if actual.requirement_binding != **binding || route_bytes(&actual.route)? != expected_route
        {
            return Err("reviewed dirty-refresh parent candidate binding or route differs".into());
        }
    }
    if found.len() != bindings.len() {
        return Err("dirty-refresh parent contains unreviewed route candidates".into());
    }
    Ok(found)
}

fn emitter_candidates<'a>(
    structured: &'a StructuredLeafCandidatesReport,
    route: &SourceActionRouteCandidate,
) -> Result<Vec<&'a StructuredLeafCandidate>, String> {
    let mut ids = BTreeSet::new();
    let mut found = Vec::new();
    for candidate in &structured.candidates {
        if !ids.insert(&candidate.identity_fingerprint) {
            return Err("dirty-refresh parent contains duplicate candidate IDs".into());
        }
        if same_emitter(&candidate.route, route)
            || candidate.requirement_binding.requirement_id == pins::REQUIREMENT
        {
            found.push(candidate);
        }
    }
    Ok(found)
}

fn same_emitter(
    candidate: &SourceActionRouteCandidate,
    expected: &SourceActionRouteCandidate,
) -> bool {
    candidate.construction.path == expected.construction.path
        && candidate.construction.span == expected.construction.span
}

fn route_bytes(route: &SourceActionRouteCandidate) -> Result<Vec<u8>, String> {
    serde_json::to_vec(route).map_err(|error| error.to_string())
}
