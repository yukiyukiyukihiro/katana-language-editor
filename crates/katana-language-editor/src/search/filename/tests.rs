use super::{FilenameOptions, FilenameQuery};

#[test]
fn all_option_combinations_are_applied() {
    for flags in 0..8 {
        let options = FilenameOptions::new()
            .with_case_sensitive(flags & 1 != 0)
            .with_whole_word(flags & 2 != 0)
            .with_regex(flags & 4 != 0);
        let query = if flags & 4 != 0 {
            "read(me)?"
        } else {
            "readme"
        };
        let compiled = FilenameQuery::compile(query, "", "", options);
        let case_matches = flags & 1 == 0;
        let word_matches = flags & 2 == 0;
        assert_eq!(compiled.is_match("README", "README"), case_matches);
        assert!(compiled.is_match("readme", "readme"));
        assert_eq!(compiled.is_match("xreadme", "xreadme"), word_matches);
        assert_eq!(compiled.is_match("Readme", "Readme"), case_matches);
        assert!(compiled.query_error().is_none());
    }
}

#[test]
fn query_matches_name_or_relative_path_but_filters_path_only() {
    let query = FilenameQuery::compile("needle", "^docs/", "secret", FilenameOptions::new());
    assert!(query.is_match("needle.txt", "docs/plain.txt"));
    assert!(query.is_match("plain.txt", "docs/needle.txt"));
    assert!(!query.is_match("needle.txt", "other/plain.txt"));
    assert!(!query.is_match("plain.txt", "docs/secret-needle.txt"));
}

#[test]
fn invalid_query_keeps_typed_error_and_disables_only_query_filter() {
    let query = FilenameQuery::compile(
        "[",
        "^docs/",
        "private",
        FilenameOptions::new().with_regex(true),
    );
    assert!(query.query_error().is_some());
    assert!(query.is_match("plain", "docs/plain"));
    assert!(!query.is_match("plain", "other/plain"));
    assert!(!query.is_match("plain", "docs/private"));
}

#[test]
fn filters_keep_valid_segments_and_report_trimmed_invalid_segment() {
    let query = FilenameQuery::compile("", " ,  ", " [ ,valid , ", FilenameOptions::new());
    assert!(!query.has_include_patterns());
    assert!(query.has_exclude_patterns());
    assert_eq!(query.exclude_issues().len(), 1);
    assert_eq!(query.exclude_issues()[0].index(), 0);
    assert_eq!(query.exclude_issues()[0].pattern(), "[");
    assert!(!query.exclude_issues()[0].error().to_string().is_empty());
    assert!(!query.is_match("x", "valid"));
    assert!(query.is_match("x", "other"));
}

#[test]
fn filter_case_is_independent_and_segments_are_trimmed_and_split_literally() {
    let query = FilenameQuery::compile("", " , ^Docs/ ,", "BLOCK", FilenameOptions::new());
    assert!(query.is_match("x", "Docs/file"));
    assert!(!query.is_match("x", "docs/file"));
    assert!(!query.is_match("x", "Docs/BLOCK"));

    let comma = FilenameQuery::compile("", "foo\\,bar", "", FilenameOptions::new());
    assert!(comma.has_include_patterns());
    assert_eq!(comma.include_issues().len(), 1);
    assert_eq!(comma.include_issues()[0].index(), 0);
    assert!(comma.is_match("x", "bar"));
    let class_comma = FilenameQuery::compile("", "[a,b]", "", FilenameOptions::new());
    assert_eq!(class_comma.include_issues().len(), 1);
    assert_eq!(class_comma.include_issues()[0].index(), 0);
    assert_eq!(class_comma.include_issues()[0].pattern(), "[a");
    assert!(class_comma.has_include_patterns());
    assert!(class_comma.is_match("x", "b]"));
    assert!(!class_comma.is_match("x", "a"));

    let indexed_issue = FilenameQuery::compile("", ",,[,valid,", "", FilenameOptions::new());
    assert_eq!(indexed_issue.include_issues()[0].index(), 2);
    assert_eq!(indexed_issue.include_issues()[0].pattern(), "[");
}

#[test]
fn empty_query_and_unicode_scalars_are_preserved() {
    let empty = FilenameQuery::compile("", "", "", FilenameOptions::default());
    assert!(empty.is_match("anything", "anywhere"));
    assert!(!empty.has_include_patterns() && !empty.has_exclude_patterns());

    let star = FilenameQuery::compile("⭐️", "", "", FilenameOptions::default());
    let plain = FilenameQuery::compile("☆", "", "", FilenameOptions::default());
    assert!(star.is_match("⭐️.txt", "⭐️.txt"));
    assert!(!star.is_match("☆.txt", "☆.txt"));
    assert!(plain.is_match("☆.txt", "☆.txt"));
}
