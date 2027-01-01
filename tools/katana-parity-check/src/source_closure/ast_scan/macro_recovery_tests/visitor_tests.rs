use super::*;

#[test]
fn visitor_recovers_inventory_branches_once_and_keeps_macro_provenance_unresolved()
-> Result<(), String> {
    let source = r#"
        struct State { ready: bool }
        struct CommandInventoryItem { is_available: fn(&State) -> bool }
        enum AppAction { Available }
        fn commands() -> Vec<CommandInventoryItem> {
            vec![CommandInventoryItem {
                is_available: |state| if state.ready {
                    let _ = AppAction::Available;
                    true
                } else {
                    false
                },
            }]
        }
    "#;
    let state = scan_source(source, "inventory")?;
    assert_inventory_macro_evidence(&state)
}

fn assert_inventory_macro_evidence(
    state: &crate::source_closure::scan_state::ScanState,
) -> Result<(), String> {
    if state.edges.iter().filter(|edge| edge.kind == "if").count() != 1 {
        return Err("inventory availability branch was not recovered exactly once".to_string());
    }
    if !state.unresolved_edges.iter().any(|edge| {
        edge.kind == "macro_boundary"
            && edge
                .to_symbol
                .as_deref()
                .is_some_and(|reason| reason.contains("syntax-only"))
    }) {
        return Err("inventory macro boundary was not retained".to_string());
    }
    assert_recovered_macro_construction(state)
}

fn assert_recovered_macro_construction(
    state: &crate::source_closure::scan_state::ScanState,
) -> Result<(), String> {
    let construction = state
        .action_constructions
        .iter()
        .find(|construction| construction.variant.as_deref() == Some("Available"))
        .ok_or_else(|| "recovered action construction missing".to_string())?;
    if !construction
        .input_origin_candidates
        .iter()
        .any(|candidate| {
            candidate.kind == "macro_token_boundary"
                && candidate
                    .unresolved_reason
                    .as_deref()
                    .is_some_and(|reason| reason.contains("does not prove"))
        })
    {
        return Err("macro token input boundary was not retained".to_string());
    }
    Ok(())
}

#[test]
fn visitor_retains_repeat_count_calls_and_branches_once() -> Result<(), String> {
    let source = "fn commands() { vec![if value() { 1 } else { 2 }; if flag() { count() } else { other() }]; }";
    let state = scan_source(source, "repeat-count")?;
    if state.edges.iter().filter(|edge| edge.kind == "if").count() != 2 {
        return Err("repeat value and count branches were not both recovered".to_string());
    }
    for symbol in ["value", "flag", "count", "other"] {
        if !state.edges.iter().any(|edge| {
            edge.kind == "call"
                && edge.to_symbol.as_deref().is_some_and(|target| {
                    target == symbol || target.starts_with(&format!("{symbol} ("))
                })
        }) {
            return Err(format!("repeat expression call was not retained: {symbol}"));
        }
    }
    if !state
        .unresolved_edges
        .iter()
        .any(|edge| edge.kind == "macro_boundary")
    {
        return Err("repeat macro boundary was not retained".to_string());
    }
    Ok(())
}

#[test]
fn visitor_does_not_open_nested_unknown_macro_body() -> Result<(), String> {
    let state = scan_source(
        "enum AppAction { Hidden } fn commands() { vec![custom![AppAction::Hidden]]; }",
        "nested",
    )?;
    if !state.action_constructions.is_empty() {
        return Err("nested unknown macro body was incorrectly opened".to_string());
    }
    if !state
        .unresolved_edges
        .iter()
        .any(|edge| edge.kind == "macro_boundary")
    {
        return Err("nested unknown macro boundary was not retained".to_string());
    }
    Ok(())
}
