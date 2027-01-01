use super::{FilenameOptions, FilenameQuery};

#[test]
fn valid_invalid_and_empty_queries_replace_only_the_query_filter() {
    let options = FilenameOptions::new();
    let initial = FilenameQuery::compile("alpha", "^docs/", "private", options);
    assert!(initial.is_match("alpha.txt", "docs/alpha.txt"));

    let invalid = initial.with_query("[", options.with_regex(true));
    assert!(invalid.query_error().is_some());
    assert!(invalid.is_match("plain.txt", "docs/plain.txt"));
    assert!(!invalid.is_match("plain.txt", "other/plain.txt"));
    assert!(!invalid.is_match("plain.txt", "docs/private.txt"));

    let empty = invalid.with_query("", options);
    assert!(empty.query_error().is_none());
    assert!(empty.is_match("plain.txt", "docs/plain.txt"));

    let restored = empty.with_query("beta", options);
    assert!(restored.query_error().is_none());
    assert!(restored.is_match("beta.txt", "docs/beta.txt"));
    assert!(!restored.is_match("alpha.txt", "docs/alpha.txt"));
}

#[test]
fn case_and_word_options_are_recompiled_for_each_reuse() {
    let query = FilenameQuery::compile("", "", "", FilenameOptions::new())
        .with_query("Read", FilenameOptions::new());
    assert!(query.is_match("read", "read"));

    let case_sensitive = query.with_query("Read", FilenameOptions::new().with_case_sensitive(true));
    assert!(!case_sensitive.is_match("read", "read"));
    assert!(case_sensitive.is_match("Read", "Read"));

    let whole_word = case_sensitive.with_query(
        "Read",
        FilenameOptions::new()
            .with_case_sensitive(true)
            .with_whole_word(true),
    );
    assert!(!whole_word.is_match("xRead", "xRead"));
    assert!(whole_word.is_match("Read.txt", "Read.txt"));
}

#[test]
fn regex_options_replace_previous_case_and_word_options() {
    let query = FilenameQuery::compile("", "", "", FilenameOptions::new()).with_query(
        "Read",
        FilenameOptions::new()
            .with_case_sensitive(true)
            .with_whole_word(true),
    );
    let regex = query.with_query("read(me)?", FilenameOptions::new().with_regex(true));
    assert!(regex.is_match("read", "read"));
    assert!(regex.is_match("readme", "readme"));
    assert!(regex.is_match("READ", "READ"));
    assert!(regex.is_match("xread", "xread"));

    let regex_case_sensitive = regex.with_query(
        "read(me)?",
        FilenameOptions::new()
            .with_regex(true)
            .with_case_sensitive(true),
    );
    assert!(!regex_case_sensitive.is_match("READ", "READ"));
}

#[test]
fn query_reuse_preserves_compiled_filters_and_issue_metadata() {
    let options = FilenameOptions::new();
    let query = FilenameQuery::compile("start", "^docs/,[", "private,[", options);
    let include_error = query.include_issues()[0].error().to_string();
    let exclude_error = query.exclude_issues()[0].error().to_string();
    assert_filter_issues_unchanged(&query, &include_error, &exclude_error);

    let reused = query.with_query("next", options.with_regex(true));
    assert_filter_issues_unchanged(&reused, &include_error, &exclude_error);
    assert!(reused.is_match("next.txt", "docs/next.txt"));
    assert!(!reused.is_match("next.txt", "Docs/next.txt"));
    assert!(!reused.is_match("next.txt", "docs/private.txt"));
    assert!(!reused.is_match("next.txt", "other/next.txt"));
}

fn assert_filter_issues_unchanged(query: &FilenameQuery, include_error: &str, exclude_error: &str) {
    assert_eq!(query.include_issues().len(), 1);
    assert_eq!(query.include_issues()[0].index(), 1);
    assert_eq!(query.include_issues()[0].pattern(), "[");
    assert_eq!(query.include_issues()[0].error().to_string(), include_error);
    assert_eq!(query.exclude_issues().len(), 1);
    assert_eq!(query.exclude_issues()[0].index(), 1);
    assert_eq!(query.exclude_issues()[0].pattern(), "[");
    assert_eq!(query.exclude_issues()[0].error().to_string(), exclude_error);
}
