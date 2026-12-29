use super::{fixture::Inputs, parent, pins, select, source};
use crate::source_closure::{
    fingerprint::sha256_hex,
    source_action_binding::{SourceActionFact, SourceActionRouteCandidate},
    structured_leaf_candidates::StructuredLeafCandidate,
};

const SEARCH_GUARD_SOURCE_LINE: usize = 150;

#[path = "core_boundary_tests.rs"]
mod core_boundary;
#[path = "source_mutation.rs"]
mod source_mutation;
use source_mutation::{mutate_line, reject_source_bytes};
#[path = "guard_tampers.rs"]
mod guard_tampers;
pub(super) use guard_tampers::GUARD_TAMPERS;

pub(super) fn index(
    candidates: &[StructuredLeafCandidate],
    fingerprint: &str,
) -> Result<usize, String> {
    candidates
        .iter()
        .position(|candidate| candidate.identity_fingerprint == fingerprint)
        .ok_or_else(|| "missing exact dirty-refresh candidate".into())
}

pub(super) fn reject_candidates(
    input: &Inputs,
    candidates: &[StructuredLeafCandidate],
    expected: &str,
) -> Result<(), String> {
    let error = select(
        candidates,
        &input.branch_catalog,
        &input.action_origins,
        &input.sources(),
        input.core.as_bytes(),
    )
    .err()
    .ok_or("candidate tamper was accepted")?;
    assert!(error.contains(expected), "{error}");
    Ok(())
}

pub(super) fn reject_route_fact(input: &Inputs, kind: &str, field: &str) -> Result<(), String> {
    let mut candidates = input.source_leaf_candidates.candidates.clone();
    let index = index(&candidates, pins::OUTCOMES[0].fingerprint)?;
    let fact = fact_mut(&mut candidates[index].route, kind)?;
    match field {
        "path" => fact.path.push_str(".wrong"),
        "sha256" => fact.sha256.push('0'),
        "span" => fact.span.push('0'),
        _ => return Err("unknown fact field".into()),
    }
    reject_candidates(input, &candidates, "complete action route differs")
}

fn fact_mut<'a>(
    route: &'a mut SourceActionRouteCandidate,
    kind: &str,
) -> Result<&'a mut SourceActionFact, String> {
    match kind {
        "definition" => Ok(&mut route.definition),
        "construction" => Ok(&mut route.construction),
        "dispatch" => Ok(&mut route.dispatch),
        "pattern" => Ok(&mut route.dispatch_variant_pattern),
        _ => Err("unknown route fact".into()),
    }
}

pub(super) fn reject_route_metadata(input: &Inputs) -> Result<(), String> {
    let mut candidates = input.source_leaf_candidates.candidates.clone();
    let index = index(&candidates, pins::OUTCOMES[0].fingerprint)?;
    let original = candidates[index].clone();
    candidates[index].route.requirement_binding_ids.clear();
    reject_candidates(input, &candidates, "complete action route differs")?;
    candidates[index] = original;
    candidates[index]
        .route
        .branch_span_precision
        .push_str("-wrong");
    reject_candidates(input, &candidates, "complete action route differs")
}

pub(super) fn reject_source(
    input: &Inputs,
    path: &str,
    line: usize,
    original: &str,
    changed: &str,
) -> Result<(), String> {
    if path == pins::CORE_DOCUMENT {
        let mutated = mutate_line(&input.core, line, original, changed)?;
        let error = source::verify_supplement(mutated.as_bytes())
            .err()
            .ok_or("core tamper accepted")?;
        assert!(
            error.contains("reviewed source identity differs"),
            "{error}"
        );
        return Ok(());
    }
    let mut sources = input.sources.clone();
    let index = sources
        .iter()
        .position(|(p, _, _)| p == path)
        .ok_or("missing authenticated source")?;
    sources[index].2 = mutate_line(&sources[index].2, line, original, changed)?;
    for refresh_hash in [false, true] {
        if refresh_hash {
            sources[index].1 = sha256_hex(sources[index].2.as_bytes());
        }
        reject_source_bytes(input, &sources)?;
    }
    Ok(())
}

pub(super) fn reject_branches(
    input: &Inputs,
    branches: &crate::source_closure::artifact_model::BranchCatalogArtifact,
) -> Result<(), String> {
    let error = select(
        &input.source_leaf_candidates.candidates,
        branches,
        &input.action_origins,
        &input.sources(),
        input.core.as_bytes(),
    )
    .err()
    .ok_or("branch population tamper accepted")?;
    assert!(
        error.contains("handler branch is missing or duplicated"),
        "{error}"
    );
    Ok(())
}

pub(super) fn assert_core_boundary(
    input: &Inputs,
    raw: &[(&str, &str, &str)],
) -> Result<(), String> {
    core_boundary::verify(input, raw)
}

pub(super) fn reject_construction_swap(input: &Inputs) -> Result<(), String> {
    let mut candidates = input.source_leaf_candidates.candidates.clone();
    let index = index(&candidates, pins::OUTCOMES[0].fingerprint)?;
    let original = &candidates[index].route.construction;
    let different = input
        .source_action_bindings
        .candidates
        .iter()
        .find(|route| {
            route.action_variant == "UpdateBuffer" && route.construction.path != original.path
        })
        .ok_or("actual T3 has no separate UpdateBuffer construction to substitute")?;
    candidates[index].route.construction = different.construction.clone();
    reject_candidates(input, &candidates, "complete action route differs")
}

pub(super) fn reject_parent_binding_order(input: &Inputs) -> Result<(), String> {
    let mut t3 = input.source_action_bindings.clone();
    let route = t3
        .candidates
        .iter_mut()
        .find(|route| route.construction.span == pins::ROUTE_FACTS[1].2)
        .ok_or("actual canonical emitter route missing")?;
    route.requirement_binding_ids.swap(0, 1);
    let error = parent::select(
        &input.all_requirement_bindings,
        &t3,
        &input.source_leaf_candidates,
        &input.branch_catalog,
    )
    .err()
    .ok_or("formal route accepted reordered T2 binding IDs")?;
    assert!(
        error.contains("complete parent T3 route differs"),
        "{error}"
    );
    Ok(())
}
