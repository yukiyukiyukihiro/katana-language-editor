use super::{
    FilenameOptions, FilenameSearchOutcome as Outcome, FilenameSearchState as State, assert_paths,
    search_input, steady, workspace,
};

#[test]
fn entering_include_clears_then_same_key_stays_clear_until_query_changes() {
    let ws = workspace(&["foo.rs", "foo.txt", "other.rs"]);
    let mut state = State::default();
    let options = FilenameOptions::new();
    let first = search_input(&mut state, Some(&ws), ("", ""), ("", "rs", ""), options);
    assert_eq!(first, Outcome::Cleared);
    assert_paths(&state, &[]);
    assert!(!state.plan().has_include_patterns());
    assert_eq!(
        steady(&mut state, Some(&ws), "", "rs", ""),
        Outcome::Unchanged
    );
    assert!(state.plan().has_include_patterns());
    assert_paths(&state, &[]);
    assert_eq!(
        steady(&mut state, Some(&ws), "foo", "rs", ""),
        Outcome::Recomputed
    );
    assert_paths(&state, &["foo.rs"]);
}

#[test]
fn deleting_include_recomputes_with_old_filter_then_retains_on_same_key() {
    let ws = workspace(&["foo.rs", "foo.txt"]);
    let mut state = State::default();
    steady(&mut state, Some(&ws), "", "rs", "");
    let outcome = search_input(
        &mut state,
        Some(&ws),
        ("rs", ""),
        ("", "", ""),
        FilenameOptions::new(),
    );
    assert_eq!(outcome, Outcome::Recomputed);
    assert_paths(&state, &["foo.rs"]);
    assert_eq!(
        steady(&mut state, Some(&ws), "", "", ""),
        Outcome::Unchanged
    );
    assert!(!state.plan().has_include_patterns());
    assert_paths(&state, &["foo.rs"]);
    assert_eq!(
        steady(&mut state, Some(&ws), "foo", "", ""),
        Outcome::Recomputed
    );
    assert_paths(&state, &["foo.rs", "foo.txt"]);
}

#[test]
fn options_change_also_recomputes_after_entering_a_filter() {
    let ws = workspace(&["foo.rs", "foo.txt"]);
    let mut state = State::default();
    let input = ("", "rs", "");
    search_input(
        &mut state,
        Some(&ws),
        ("", ""),
        input,
        FilenameOptions::new(),
    );
    steady(&mut state, Some(&ws), "", "rs", "");
    let options = FilenameOptions::new().with_regex(true);
    let outcome = search_input(&mut state, Some(&ws), ("rs", ""), input, options);
    assert_eq!(outcome, Outcome::Recomputed);
    assert_paths(&state, &["foo.rs"]);
}

#[test]
fn entering_exclude_clears_then_retains_until_query_changes() {
    let ws = workspace(&["foo.rs", "foo.txt"]);
    let mut state = State::default();
    let options = FilenameOptions::new();
    let first = search_input(&mut state, Some(&ws), ("", ""), ("", "", "rs"), options);
    assert_eq!(first, Outcome::Cleared);
    assert_eq!(
        steady(&mut state, Some(&ws), "", "", "rs"),
        Outcome::Unchanged
    );
    assert_paths(&state, &[]);
    assert_eq!(
        steady(&mut state, Some(&ws), "foo", "", "rs"),
        Outcome::Recomputed
    );
    assert_paths(&state, &["foo.txt"]);
}

#[test]
fn deleting_exclude_retains_old_filtered_results_on_the_next_empty_frame() {
    let ws = workspace(&["foo.rs", "foo.txt"]);
    let mut state = State::default();
    let options = FilenameOptions::new();
    steady(&mut state, Some(&ws), "", "", "rs");
    let removed = search_input(&mut state, Some(&ws), ("", "rs"), ("", "", ""), options);
    assert_eq!(removed, Outcome::Recomputed);
    assert_paths(&state, &["foo.txt"]);
    assert_eq!(
        steady(&mut state, Some(&ws), "", "", ""),
        Outcome::Unchanged
    );
    assert_paths(&state, &["foo.txt"]);
}
