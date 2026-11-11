#[path = "branch_effect_helpers.rs"]
mod helpers;
#[path = "branch_effect_terminal_helpers.rs"]
mod terminal;

use super::*;
use helpers::{
    BRANCH_OUTCOME_BODY, assert_branch_outcome_facts, assert_branch_outcome_outputs_change,
    branch_outcome_bytes,
};
use terminal::{
    LITERAL_NONE_SOURCE, TERMINAL_EFFECT_BODY, assert_literal_none_outcome_shapes,
    assert_terminal_effect_outputs_change, assert_terminal_effect_route,
    assert_terminal_effect_zero, terminal_effect_bytes,
};

#[test]
fn branch_outcome_candidates_are_individual_ast_facts_and_fail_closed() -> TestResult {
    let (first, route, state) = branch_outcome_bytes("branch-outcomes", BRANCH_OUTCOME_BODY)?;
    assert_branch_outcome_facts(&state, &route)?;
    assert_branch_outcome_outputs_change(&first, BRANCH_OUTCOME_BODY)?;
    Ok(())
}

#[test]
fn terminal_effect_candidate_index_is_ast_provenance_only_and_fails_closed() -> TestResult {
    let (first, route, unresolved) =
        terminal_effect_bytes("terminal-candidates-a", TERMINAL_EFFECT_BODY)?;
    let (identical, identical_route, _) =
        terminal_effect_bytes("terminal-candidates-b", TERMINAL_EFFECT_BODY)?;
    assert_eq!(first, identical);
    assert_eq!(route, identical_route);
    assert_terminal_effect_route(&route);
    assert!(unresolved);
    assert_terminal_effect_outputs_change(&first, TERMINAL_EFFECT_BODY)?;
    let (_, zero_route, zero_unresolved) =
        terminal_effect_bytes("terminal-candidates-zero", "let value = 1;")?;
    assert_terminal_effect_zero(&zero_route, zero_unresolved);
    Ok(())
}

#[test]
fn branch_outcome_records_only_standalone_literal_none_syntax() -> TestResult {
    let (state, _discovered, root) = scan_source_fixture(
        "branch-literal-none",
        &[("src/lib.rs", LITERAL_NONE_SOURCE)],
        "src/lib.rs",
    )?;
    let definition = state
        .method_definitions
        .iter()
        .find(|definition| definition.method == "handle_bold")
        .ok_or_else(|| test_error("handler definition missing"))?;
    assert_literal_none_outcome_shapes(&definition.branch_outcome_candidates);
    cleanup_dir(root)?;
    Ok(())
}
