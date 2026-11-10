use super::{
    FilenameOptions, FilenameSearchOutcome as Outcome, FilenameSearchState as State, assert_paths,
    file, search_input, steady, workspace,
};

#[test]
fn absent_workspace_retains_results_updates_key_and_restoration_recomputes() {
    let mut ws = workspace(&["foo.rs"]);
    let mut state = State::default();
    steady(&mut state, Some(&ws), "foo", "", "");
    assert_eq!(
        steady(&mut state, None, "foo", "", ""),
        Outcome::RetainedWithoutWorkspace
    );
    assert_paths(&state, &["foo.rs"]);
    assert_eq!(
        steady(&mut state, None, "bar", "", ""),
        Outcome::RetainedWithoutWorkspace
    );
    assert_paths(&state, &["foo.rs"]);
    assert_eq!(steady(&mut state, None, "bar", "", ""), Outcome::Unchanged);
    ws.tree = vec![file("bar.txt")];
    assert_eq!(
        steady(&mut state, Some(&ws), "bar", "", ""),
        Outcome::Recomputed
    );
    assert_paths(&state, &["bar.txt"]);
}

#[test]
fn empty_input_clears_before_the_workspace_none_retention_branch() {
    let ws = workspace(&["foo.rs"]);
    let mut state = State::default();
    steady(&mut state, Some(&ws), "foo", "", "");
    assert_eq!(steady(&mut state, None, "", "", ""), Outcome::Cleared);
    assert_paths(&state, &[]);
    assert_eq!(steady(&mut state, None, "", "", ""), Outcome::Unchanged);
    assert_eq!(steady(&mut state, Some(&ws), "", "", ""), Outcome::Cleared);
}

#[test]
fn invalid_only_filters_clear_even_with_nonempty_post_input_filters() {
    let ws = workspace(&["foo.rs"]);
    for present in [Some(&ws), None] {
        let mut state = State::default();
        steady(&mut state, Some(&ws), "foo", "", "");
        let outcome = search_input(
            &mut state,
            present,
            ("[", "("),
            ("", "rs", "skip"),
            FilenameOptions::new(),
        );
        assert_eq!(outcome, Outcome::Cleared);
        assert_paths(&state, &[]);
        assert_eq!(state.plan().include_issues().len(), 1);
        assert_eq!(state.plan().exclude_issues().len(), 1);
    }
}

#[test]
fn empty_raw_filters_do_not_clear_a_nonempty_pre_input_plan_without_workspace() {
    let ws = workspace(&["foo.rs"]);
    let mut state = State::default();
    steady(&mut state, Some(&ws), "foo", "", "");
    let outcome = search_input(
        &mut state,
        None,
        ("rs", ""),
        ("", "", ""),
        FilenameOptions::new(),
    );
    assert_eq!(outcome, Outcome::RetainedWithoutWorkspace);
    assert_paths(&state, &["foo.rs"]);
    assert_eq!(steady(&mut state, None, "", "", ""), Outcome::Unchanged);
    assert_paths(&state, &["foo.rs"]);
}

#[test]
fn whitespace_and_empty_segments_count_as_no_compiled_filters() {
    let ws = workspace(&["foo.rs"]);
    let mut state = State::default();
    steady(&mut state, Some(&ws), "foo", "", "");
    assert_eq!(
        steady(&mut state, Some(&ws), "", " , \t,", " , "),
        Outcome::Cleared
    );
    assert_paths(&state, &[]);
    assert!(state.plan().include_issues().is_empty());
    assert!(state.plan().exclude_issues().is_empty());
}
