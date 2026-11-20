use super::{fixture::Inputs, parent, pins, select, source};
use crate::source_closure::{
    fingerprint::sha256_hex,
    source_action_binding::{SourceActionFact, SourceActionRouteCandidate},
    structured_leaf_candidates::StructuredLeafCandidate,
};

const SEARCH_GUARD_SOURCE_LINE: usize = 150;

#[path = "core_boundary_tests.rs"]
mod core_boundary;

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

fn mutate_line(text: &str, line: usize, original: &str, changed: &str) -> Result<String, String> {
    let mut lines = text.split_inclusive('\n').collect::<Vec<_>>();
    let target = lines
        .get_mut(line - 1)
        .ok_or("source tamper line missing")?;
    if target.trim() != original {
        return Err(format!("unexpected source tamper original at line {line}"));
    }
    let replacement = target.replacen(original, changed, 1);
    *target = &replacement;
    let mutated = lines.concat();
    let changed_lines = text
        .lines()
        .zip(mutated.lines())
        .enumerate()
        .filter_map(|(index, (old, new))| (old != new).then_some(index + 1))
        .collect::<Vec<_>>();
    assert_eq!(changed_lines, [line]);
    if line == SEARCH_GUARD_SOURCE_LINE {
        assert_eq!(text.lines().nth(66).map(str::trim), Some(original));
        assert_eq!(text.lines().nth(66), mutated.lines().nth(66));
    }
    Ok(mutated)
}

fn reject_source_bytes(input: &Inputs, sources: &[(String, String, String)]) -> Result<(), String> {
    let borrowed = sources
        .iter()
        .map(|(p, h, t)| (p.as_str(), h.as_str(), t.as_str()))
        .collect::<Vec<_>>();
    let error = select(
        &input.source_leaf_candidates.candidates,
        &input.branch_catalog,
        &input.action_origins,
        &borrowed,
        input.core.as_bytes(),
    )
    .err()
    .ok_or("source tamper accepted")?;
    assert!(
        error.contains("reviewed source identity differs"),
        "{error}"
    );
    Ok(())
}

pub(super) const GUARD_TAMPERS: &[(&str, usize, &str, &str)] = &[
    (
        pins::DOCUMENT,
        SEARCH_GUARD_SOURCE_LINE,
        "if self.state.search.doc_search_open {",
        "if !self.state.search.doc_search_open {",
    ),
    (
        pins::DOCUMENT,
        139,
        "if !katana_core::workspace::TreeEntry::path_is_html(&path) {",
        "if katana_core::workspace::TreeEntry::path_is_html(&path) {",
    ),
    (pins::DOCUMENT, 136, "if !changed {", "if changed {"),
    (
        pins::CORE_DOCUMENT,
        71,
        "self.is_dirty = true;",
        "self.is_dirty = false;",
    ),
    (
        "crates/katana-ui/src/shell_ui/shell_ui_update.rs",
        170,
        "if elapsed > DIAGNOSTICS_DEBOUNCE_MS {",
        "if elapsed == 0 {",
    ),
];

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
