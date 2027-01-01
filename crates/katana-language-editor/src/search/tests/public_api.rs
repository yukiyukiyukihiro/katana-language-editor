use crate::search::{SearchOptions, SearchScope};

#[test]
fn constructor_and_builders_set_expected_values() {
    let options = SearchOptions::new(SearchScope::MarkdownText)
        .with_case_sensitive(true)
        .with_whole_word(true)
        .with_regex(true);

    assert!(options.case_sensitive);
    assert!(options.whole_word);
    assert!(options.regex);
    assert_eq!(options.scope, SearchScope::MarkdownText);
}

#[test]
fn constructor_and_default_disable_search_flags() {
    let constructed = SearchOptions::new(SearchScope::Source);
    let default = SearchOptions::default();

    for options in [constructed, default] {
        assert!(!options.case_sensitive);
        assert!(!options.whole_word);
        assert!(!options.regex);
    }
    assert_eq!(constructed.scope, SearchScope::Source);
    assert_eq!(default.scope, SearchScope::Source);
}
