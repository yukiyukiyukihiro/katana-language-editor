use proc_macro2::Span;

use super::super::state::ScanState;
use super::ControlFlowKind;

#[test]
fn known_control_flow_kinds_round_trip() {
    for kind in ControlFlowKind::all() {
        assert_eq!(ControlFlowKind::parse(kind.as_str()), Some(*kind));
    }
    assert_eq!(ControlFlowKind::parse("call"), None);
    assert_eq!(ControlFlowKind::parse("unknown26k"), None);
}

#[test]
fn structural_edge_is_kept_without_becoming_unresolved() {
    let mut state = ScanState::default();
    let id = state.add_structural_edge(
        "src/lib.rs",
        ControlFlowKind::If,
        "run",
        Some("condition"),
        Span::call_site(),
    );

    assert_eq!(id, "edge:000000");
    assert_eq!(state.edges.len(), 1);
    assert!(state.unresolved_edges.is_empty());
    assert_eq!(state.edges[0].kind, "if");
    assert_eq!(state.edges[0].to_path, None);
    assert_eq!(state.edges[0].to_symbol.as_deref(), Some("condition"));
}

#[test]
fn target_keeps_references_from_before_and_after_its_scan() {
    let mut state = ScanState::default();
    let target = "src/lib.rs";
    let before = state.add_edge(
        "src/a.rs",
        "call",
        "a",
        Some(target),
        None,
        Span::call_site(),
    );
    state.record_file(target.into(), "fixture-sha".into());
    let after = state.add_edge(
        "src/b.rs",
        "use",
        "b",
        Some(target),
        None,
        Span::call_site(),
    );

    state.finalize_unscanned_targets();
    assert_eq!(state.files[target].incoming_edges, [before, after].into());
    assert!(state.unresolved_edges.is_empty());
}

#[test]
fn ordinary_edge_keeps_none_target_unresolved_even_for_control_flow_kind() {
    let mut state = ScanState::default();
    state.add_edge(
        "src/lib.rs",
        "if",
        "run",
        None,
        Some("condition"),
        Span::call_site(),
    );

    assert_eq!(state.edges.len(), 1);
    assert_eq!(state.unresolved_edges.len(), 1);
    assert_eq!(state.unresolved_edges[0].kind, "if");
}

#[test]
fn ordinary_and_structural_edges_have_identical_facts_for_every_kind() {
    for kind in ControlFlowKind::all() {
        assert_ordinary_and_structural_edges_match(*kind);
    }
}

fn assert_ordinary_and_structural_edges_match(kind: ControlFlowKind) {
    let mut ordinary = ScanState::default();
    let mut structural = ScanState::default();
    ordinary.add_edge(
        "src/lib.rs",
        kind.as_str(),
        "run",
        None,
        Some("label"),
        Span::call_site(),
    );
    structural.add_structural_edge("src/lib.rs", kind, "run", Some("label"), Span::call_site());

    let ordinary_edge = &ordinary.edges[0];
    let structural_edge = &structural.edges[0];
    assert_eq!(ordinary_edge.id, structural_edge.id);
    assert_eq!(ordinary_edge.from_file, structural_edge.from_file);
    assert_eq!(ordinary_edge.kind, structural_edge.kind);
    assert_eq!(ordinary_edge.from_symbol, structural_edge.from_symbol);
    assert_eq!(ordinary_edge.to_path, structural_edge.to_path);
    assert_eq!(ordinary_edge.to_symbol, structural_edge.to_symbol);
    assert_eq!(
        ordinary_edge.lexical_resolution,
        structural_edge.lexical_resolution
    );
    assert_eq!(ordinary_edge.span, structural_edge.span);
    assert_eq!(ordinary.unresolved_edges.len(), 1);
    assert!(structural.unresolved_edges.is_empty());
}
