use super::{
    FilenameOptions, FilenameSearchOutcome as Outcome, FilenameSearchState as State, assert_paths,
    file, search_input, steady, workspace,
};

const FILTERS: (&str, &str) = ("[,rs", "(,skip");
const INPUT: (&str, &str, &str) = ("[", "[,rs", "(,skip");

#[test]
fn explicit_workspace_clear_preserves_plan_and_forces_same_input_recomputation() {
    let mut ws = workspace(&["foo.rs", "foo.txt", "skip.rs"]);
    let mut state = State::default();
    let options = FilenameOptions::new().with_regex(true);
    let outcome = search_input(&mut state, Some(&ws), FILTERS, INPUT, options);
    assert_eq!(outcome, Outcome::Recomputed);
    assert_paths(&state, &["foo.rs"]);
    assert_preserved_plan(&state);
    state.clear_workspace_results();
    assert_paths(&state, &[]);
    assert_preserved_plan(&state);
    state.clear_workspace_results();
    assert_preserved_plan(&state);
    ws.tree = vec![file("bar.txt"), file("bar.rs"), file("skip.rs")];
    let outcome = search_input(&mut state, Some(&ws), FILTERS, INPUT, options);
    assert_eq!(outcome, Outcome::Recomputed);
    assert_paths(&state, &["bar.rs"]);
}

fn assert_preserved_plan(state: &State) {
    assert!(state.plan().query_error().is_some());
    assert_eq!(state.plan().include_issues()[0].pattern(), "[");
    assert_eq!(state.plan().exclude_issues()[0].pattern(), "(");
    assert!(state.plan().has_include_patterns());
    assert!(state.plan().has_exclude_patterns());
    assert!(state.plan().is_match("foo.rs", "foo.rs"));
    assert!(!state.plan().is_match("foo.txt", "foo.txt"));
    assert!(!state.plan().is_match("skip.rs", "skip.rs"));
}

#[test]
fn resetting_default_and_empty_state_is_idempotent() {
    let mut state = State::default();
    state.clear_workspace_results();
    state.clear_workspace_results();
    assert_paths(&state, &[]);
    assert!(state.plan().query_error().is_none());
    assert!(state.plan().include_issues().is_empty());
    assert!(state.plan().exclude_issues().is_empty());
    assert!(!state.plan().has_include_patterns());
    assert!(!state.plan().has_exclude_patterns());
    assert!(state.plan().is_match("foo", "foo"));
    assert_eq!(steady(&mut state, None, "", "", ""), Outcome::Cleared);
    state.clear_workspace_results();
    state.clear_workspace_results();
    assert_eq!(steady(&mut state, None, "", "", ""), Outcome::Cleared);
    assert_paths(&state, &[]);
}
