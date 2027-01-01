use std::collections::{BTreeMap, BTreeSet};

use super::super::super::super::requirement_binding::RequirementBindingResult;
use super::super::super::super::scan_state::ScanState;
use super::super::super::facts::binding_id;
use super::super::super::order::unresolved_definitions;
use super::super::super::types::SourceActionUnresolved;
use super::facts::Index;
use super::routes::append_unconstructed_dispatches;

pub(super) fn append(
    state: &ScanState,
    source_files: &BTreeMap<String, String>,
    indexed: &Index,
    requirements: &RequirementBindingResult,
    matched: &BTreeSet<String>,
    unresolved: &mut Vec<SourceActionUnresolved>,
) -> Result<Vec<String>, String> {
    unresolved.extend(unresolved_definitions(
        &state.action_definitions,
        source_files,
    ));
    let constructed = constructed_variants(indexed);
    append_unconstructed_dispatches(indexed, &constructed, unresolved);
    append_fallthroughs(state, unresolved);
    append_edges(state, unresolved)?;
    append_unconstructed_definitions(indexed, &constructed, unresolved);
    let unmatched = unmatched_ids(requirements, matched);
    append_unmatched_requirements(requirements, &unmatched, unresolved);
    Ok(unmatched)
}

fn constructed_variants(indexed: &Index) -> BTreeSet<String> {
    indexed
        .constructions
        .iter()
        .map(|construction| construction.variant.clone())
        .collect()
}

fn append_fallthroughs(state: &ScanState, unresolved: &mut Vec<SourceActionUnresolved>) {
    unresolved.extend(state.dispatch_fallthroughs.iter().map(|fallthrough| {
        SourceActionUnresolved {
            kind: "dispatch_fallthrough".into(),
            source_edge_kind: None,
            source_edge_detail: None,
            source_edge_resolution: None,
            action_variant: None,
            path: fallthrough.file.clone(),
            span: Some(fallthrough.arm_span.clone()),
            reason: "dispatch arm does not identify an AppAction variant".into(),
        }
    }));
}

fn append_edges(
    state: &ScanState,
    unresolved: &mut Vec<SourceActionUnresolved>,
) -> Result<(), String> {
    for edge in &state.unresolved_edges {
        if edge.kind.trim().is_empty() {
            return Err("unresolved scan edge kind is empty".into());
        }
        if edge
            .to_symbol
            .as_deref()
            .is_some_and(|detail| detail.trim().is_empty())
        {
            return Err("unresolved scan edge detail is empty".into());
        }
        unresolved.push(SourceActionUnresolved {
            kind: "unresolved_scan_edge".into(),
            source_edge_kind: Some(edge.kind.clone()),
            source_edge_detail: edge.to_symbol.clone(),
            source_edge_resolution: edge.lexical_resolution.clone(),
            action_variant: None,
            path: edge.from_file.clone(),
            span: Some(edge.span.clone()),
            reason: format!("unresolved source edge `{}`", edge.kind),
        });
    }
    Ok(())
}

fn append_unconstructed_definitions(
    indexed: &Index,
    constructed: &BTreeSet<String>,
    unresolved: &mut Vec<SourceActionUnresolved>,
) {
    unresolved.extend(indexed.definitions.iter().filter_map(
        |(variant, definition)| match definition {
            Ok(definition) if !constructed.contains(variant) => Some(SourceActionUnresolved {
                kind: "definition_without_construction".into(),
                source_edge_kind: None,
                source_edge_detail: None,
                source_edge_resolution: None,
                action_variant: Some(variant.clone()),
                path: definition.fact.path.clone(),
                span: Some(definition.fact.span.clone()),
                reason: "unique AppAction definition has no construction fact".into(),
            }),
            _ => None,
        },
    ));
}

pub(super) fn unmatched_ids(
    requirements: &RequirementBindingResult,
    matched: &BTreeSet<String>,
) -> Vec<String> {
    let mut unmatched = requirements
        .bindings
        .iter()
        .map(binding_id)
        .filter(|id| !matched.contains(id))
        .collect::<Vec<_>>();
    unmatched.sort();
    unmatched
}

fn append_unmatched_requirements(
    requirements: &RequirementBindingResult,
    unmatched: &[String],
    unresolved: &mut Vec<SourceActionUnresolved>,
) {
    unresolved.extend(
        requirements
            .bindings
            .iter()
            .filter(|binding| unmatched.binary_search(&binding_id(binding)).is_ok())
            .map(|binding| SourceActionUnresolved {
                kind: "requirement_without_action_route".into(),
                source_edge_kind: None,
                source_edge_detail: None,
                source_edge_resolution: None,
                action_variant: None,
                path: binding.source_path.clone(),
                span: Some(format!(
                    "{}:{}-{}",
                    binding.source_path, binding.span_start_line, binding.span_end_line
                )),
                reason: "requirement binding has no joined source action route".into(),
            }),
    );
}
