use super::{
    FilenameOptions, FilenameSearchOutcome as Outcome, FilenameSearchState as State, assert_paths,
    file, search_input, steady, workspace,
};

#[test]
fn tree_only_changes_keep_the_old_results() {
    let mut ws = workspace(&["foo.rs"]);
    let mut state = State::default();
    assert_eq!(
        steady(&mut state, Some(&ws), "foo", "", ""),
        Outcome::Recomputed
    );
    ws.tree = vec![file("foo-new.txt")];
    assert_eq!(
        steady(&mut state, Some(&ws), "foo", "", ""),
        Outcome::Unchanged
    );
    assert_paths(&state, &["foo.rs"]);
}

#[test]
fn every_post_input_raw_string_is_part_of_the_key() {
    for after in [
        ("FOO", "rs", "skip"),
        ("foo", " rs ", "skip"),
        ("foo", "rs", "skip "),
    ] {
        let mut ws = workspace(&["foo.rs"]);
        let mut state = State::default();
        steady(&mut state, Some(&ws), "foo", "rs", "skip");
        ws.tree = vec![file("foo-new.rs")];
        let outcome = search_input(
            &mut state,
            Some(&ws),
            ("rs", "skip"),
            after,
            FilenameOptions::new(),
        );
        assert_eq!(outcome, Outcome::Recomputed, "{after:?}");
        assert_paths(&state, &["foo-new.rs"]);
    }
}

#[test]
fn each_flag_alone_invalidates_the_key_even_if_matches_stay_equal() {
    let options = [
        FilenameOptions::new().with_case_sensitive(true),
        FilenameOptions::new().with_whole_word(true),
        FilenameOptions::new().with_regex(true),
    ];
    for options in options {
        let ws = workspace(&["foo.rs"]);
        let mut state = State::default();
        steady(&mut state, Some(&ws), "foo", "", "");
        let outcome = search_input(&mut state, Some(&ws), ("", ""), ("foo", "", ""), options);
        assert_eq!(outcome, Outcome::Recomputed, "{options:?}");
        assert_paths(&state, &["foo.rs"]);
        let outcome = search_input(&mut state, Some(&ws), ("", ""), ("foo", "", ""), options);
        assert_eq!(outcome, Outcome::Unchanged, "{options:?}");
    }
}

#[test]
fn changing_root_recomputes_relative_paths_without_changing_the_tree() {
    let mut ws = workspace(&["dir/foo.rs", "foo.rs"]);
    let mut state = State::default();
    steady(&mut state, Some(&ws), "", r"^foo\.rs$", "");
    assert_paths(&state, &["foo.rs"]);
    ws.root = super::path("dir");
    let outcome = steady(&mut state, Some(&ws), "", r"^foo\.rs$", "");
    assert_eq!(outcome, Outcome::Recomputed);
    assert_paths(&state, &["dir/foo.rs"]);
}

#[test]
fn only_post_input_filters_determine_key_equality() {
    let ws = workspace(&["foo.rs", "foo.txt"]);
    let mut state = State::default();
    let options = FilenameOptions::new();
    let first = search_input(
        &mut state,
        Some(&ws),
        ("rs", ""),
        ("foo", "txt", ""),
        options,
    );
    assert_eq!(first, Outcome::Recomputed);
    assert_paths(&state, &["foo.rs"]);
    let second = search_input(
        &mut state,
        Some(&ws),
        ("txt", ""),
        ("foo", "txt", ""),
        options,
    );
    assert_eq!(second, Outcome::Unchanged);
    assert_paths(&state, &["foo.rs"]);
    assert!(state.plan().is_match("foo.txt", "foo.txt"));
    assert!(!state.plan().is_match("foo.rs", "foo.rs"));
}
