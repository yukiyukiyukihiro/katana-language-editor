use super::{
    FilenameFilterSnapshot, FilenameOptions, FilenameSearchOutcome as Outcome,
    FilenameSearchState as State, assert_paths, search_input, steady, workspace,
};

#[test]
fn snapshot_exposes_original_typed_issues_with_split_positions_and_trimmed_text() {
    let snapshot = FilenameFilterSnapshot::compile(" , [ ,rs", "skip, , (");
    let include = &snapshot.include_issues()[0];
    let exclude = &snapshot.exclude_issues()[0];
    assert_eq!(include.index(), 1);
    assert_eq!(include.pattern(), "[");
    assert!(!include.error().to_string().is_empty());
    assert_eq!(exclude.index(), 2);
    assert_eq!(exclude.pattern(), "(");
    assert!(!exclude.error().to_string().is_empty());
}

#[test]
fn invalid_to_valid_include_refreshes_diagnostics_but_not_same_key_results() {
    let ws = workspace(&["foo.rs", "foo.txt"]);
    let mut state = State::default();
    let options = FilenameOptions::new();
    let outcome = search_input(&mut state, Some(&ws), ("[", ""), ("foo", "rs", ""), options);
    assert_eq!(outcome, Outcome::Recomputed);
    assert_paths(&state, &["foo.rs", "foo.txt"]);
    assert_eq!(state.plan().include_issues()[0].pattern(), "[");
    assert_eq!(
        steady(&mut state, Some(&ws), "foo", "rs", ""),
        Outcome::Unchanged
    );
    assert!(state.plan().include_issues().is_empty());
    assert!(state.plan().has_include_patterns());
    assert_paths(&state, &["foo.rs", "foo.txt"]);
    assert_eq!(
        steady(&mut state, Some(&ws), "FOO", "rs", ""),
        Outcome::Recomputed
    );
    assert_paths(&state, &["foo.rs"]);
}

#[test]
fn valid_to_invalid_include_refreshes_diagnostics_without_recomputing() {
    let ws = workspace(&["foo.rs", "foo.txt"]);
    let mut state = State::default();
    let options = FilenameOptions::new();
    let outcome = search_input(&mut state, Some(&ws), ("rs", ""), ("foo", "[", ""), options);
    assert_eq!(outcome, Outcome::Recomputed);
    assert!(state.plan().include_issues().is_empty());
    assert_paths(&state, &["foo.rs"]);
    assert_eq!(
        steady(&mut state, Some(&ws), "foo", "[", ""),
        Outcome::Unchanged
    );
    assert_eq!(state.plan().include_issues()[0].pattern(), "[");
    assert!(!state.plan().has_include_patterns());
    assert_paths(&state, &["foo.rs"]);
    assert_eq!(
        steady(&mut state, Some(&ws), "FOO", "[", ""),
        Outcome::Recomputed
    );
    assert_paths(&state, &["foo.rs", "foo.txt"]);
}

#[test]
fn exclude_diagnostics_update_in_both_directions_on_unchanged_frames() {
    let ws = workspace(&["foo.rs", "foo.txt"]);
    let mut state = State::default();
    let options = FilenameOptions::new();
    search_input(&mut state, Some(&ws), ("", "["), ("foo", "", "rs"), options);
    assert_eq!(state.plan().exclude_issues().len(), 1);
    assert_eq!(
        steady(&mut state, Some(&ws), "foo", "", "rs"),
        Outcome::Unchanged
    );
    assert!(state.plan().exclude_issues().is_empty());
    assert_paths(&state, &["foo.rs", "foo.txt"]);
    let outcome = search_input(&mut state, Some(&ws), ("", "rs"), ("foo", "", "["), options);
    assert_eq!(outcome, Outcome::Recomputed);
    assert_paths(&state, &["foo.txt"]);
    assert_eq!(
        steady(&mut state, Some(&ws), "foo", "", "["),
        Outcome::Unchanged
    );
    assert_eq!(state.plan().exclude_issues()[0].pattern(), "[");
    assert_paths(&state, &["foo.txt"]);
}

#[test]
fn diagnostics_update_even_when_unchanged_without_a_workspace() {
    let mut state = State::default();
    let options = FilenameOptions::new();
    search_input(&mut state, None, ("[", "("), ("foo", "rs", "skip"), options);
    assert_eq!(state.plan().include_issues().len(), 1);
    assert_eq!(state.plan().exclude_issues().len(), 1);
    assert_eq!(
        steady(&mut state, None, "foo", "rs", "skip"),
        Outcome::Unchanged
    );
    assert!(state.plan().include_issues().is_empty());
    assert!(state.plan().exclude_issues().is_empty());
}

#[test]
fn cleared_results_stay_empty_while_same_key_filter_diagnostics_become_valid() {
    let ws = workspace(&["foo.rs", "foo.txt"]);
    let mut state = State::default();
    let options = FilenameOptions::new();
    let outcome = search_input(
        &mut state,
        Some(&ws),
        ("[", "("),
        ("", "rs", "skip"),
        options,
    );
    assert_eq!(outcome, Outcome::Cleared);
    assert_eq!(state.plan().include_issues().len(), 1);
    assert_eq!(state.plan().exclude_issues().len(), 1);
    assert_eq!(
        steady(&mut state, Some(&ws), "", "rs", "skip"),
        Outcome::Unchanged
    );
    assert!(state.plan().include_issues().is_empty());
    assert!(state.plan().exclude_issues().is_empty());
    assert!(state.plan().has_include_patterns());
    assert!(state.plan().has_exclude_patterns());
    assert_paths(&state, &[]);
}
