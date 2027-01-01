use super::{
    FilenameOptions, FilenameSearchOutcome as Outcome, FilenameSearchState as State, assert_paths,
    search_input, steady, workspace,
};

const FLAG_CASES: &[(u8, &[&str])] = &[
    (0, &["foo.rs", "Foo.rs", "xfoo.rs", "foo.rs.bak"]),
    (1, &["foo.rs", "xfoo.rs", "foo.rs.bak"]),
    (2, &["foo.rs", "Foo.rs", "foo.rs.bak"]),
    (3, &["foo.rs", "foo.rs.bak"]),
    (4, &["foo.rs", "Foo.rs", "xfoo.rs", "foo.rs.bak", "fooXrs"]),
    (5, &["foo.rs", "xfoo.rs", "foo.rs.bak", "fooXrs"]),
    (6, &["foo.rs", "Foo.rs", "foo.rs.bak", "fooXrs"]),
    (7, &["foo.rs", "foo.rs.bak", "fooXrs"]),
];

#[test]
fn all_eight_options_are_applied_to_the_post_input_query() {
    let ws = workspace(&["foo.rs", "Foo.rs", "xfoo.rs", "foo.rs.bak", "fooXrs"]);
    for &(bits, expected) in FLAG_CASES {
        let mut state = State::default();
        let options = FilenameOptions::new()
            .with_case_sensitive(bits & 1 != 0)
            .with_whole_word(bits & 2 != 0)
            .with_regex(bits & 4 != 0);
        let outcome = search_input(&mut state, Some(&ws), ("", ""), ("foo.rs", "", ""), options);
        assert_eq!(outcome, Outcome::Recomputed);
        assert_paths(&state, expected);
    }
}

#[test]
fn invalid_query_disables_only_the_query_predicate_and_remains_diagnostic() {
    let ws = workspace(&["other.rs", "skip.rs", "foo.txt", "[.txt"]);
    let mut state = State::default();
    let options = FilenameOptions::new().with_regex(true);
    let outcome = search_input(
        &mut state,
        Some(&ws),
        ("rs", "skip"),
        ("[", "rs", "skip"),
        options,
    );
    assert_eq!(outcome, Outcome::Recomputed);
    assert!(state.plan().query_error().is_some());
    assert_paths(&state, &["other.rs"]);
    let outcome = search_input(
        &mut state,
        Some(&ws),
        ("rs", "skip"),
        ("other", "rs", "skip"),
        options,
    );
    assert_eq!(outcome, Outcome::Recomputed);
    assert!(state.plan().query_error().is_none());
    assert_paths(&state, &["other.rs"]);
}

#[test]
fn include_or_and_exclude_priority_survive_partial_invalid_lists() {
    let ws = workspace(&["a.rs", "b.txt", "skip.rs", "c.md", "upper.RS"]);
    let mut state = State::default();
    let outcome = steady(&mut state, Some(&ws), "", r"[,\.rs$,\.txt$", "(,skip");
    assert_eq!(outcome, Outcome::Recomputed);
    assert_paths(&state, &["a.rs", "b.txt"]);
    assert_eq!(state.plan().include_issues().len(), 1);
    assert_eq!(state.plan().exclude_issues().len(), 1);
}

#[test]
fn filters_remain_case_sensitive_when_query_is_case_insensitive() {
    let ws = workspace(&["FOO.RS", "foo.rs", "FOO.txt"]);
    let mut state = State::default();
    steady(&mut state, Some(&ws), "FOO", "rs$", "");
    assert_paths(&state, &["foo.rs"]);
    steady(&mut state, Some(&ws), "FOO", "", "rs$");
    assert_paths(&state, &["FOO.RS", "FOO.txt"]);
}

#[test]
fn empty_query_with_only_exclude_recomputes_instead_of_clearing() {
    let ws = workspace(&["a.rs", "b.txt"]);
    let mut state = State::default();
    assert_eq!(
        steady(&mut state, Some(&ws), "", "", "txt$"),
        Outcome::Recomputed
    );
    assert_paths(&state, &["a.rs"]);
}
