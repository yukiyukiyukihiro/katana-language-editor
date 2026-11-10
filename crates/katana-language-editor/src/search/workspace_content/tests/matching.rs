use super::assert_matches;
use crate::search::SearchError;
use crate::search::workspace_content::{WorkspaceContentOptions, WorkspaceContentQuery};

const CASE_TEXT: &str = "cat scat CAT";
type ExpectedMatch = (usize, std::ops::Range<usize>, &'static str);
type OptionCase = (bool, bool, bool, &'static [ExpectedMatch]);
const CASES: [OptionCase; 8] = [
    (
        false,
        false,
        false,
        &[
            (0, 0..3, CASE_TEXT),
            (0, 5..8, CASE_TEXT),
            (0, 9..12, CASE_TEXT),
        ],
    ),
    (
        false,
        false,
        true,
        &[(0, 0..3, CASE_TEXT), (0, 9..12, CASE_TEXT)],
    ),
    (
        false,
        true,
        false,
        &[(0, 0..3, CASE_TEXT), (0, 5..8, CASE_TEXT)],
    ),
    (false, true, true, &[(0, 0..3, CASE_TEXT)]),
    (
        true,
        false,
        false,
        &[
            (0, 0..3, CASE_TEXT),
            (0, 5..8, CASE_TEXT),
            (0, 9..12, CASE_TEXT),
        ],
    ),
    (
        true,
        false,
        true,
        &[(0, 0..3, CASE_TEXT), (0, 9..12, CASE_TEXT)],
    ),
    (
        true,
        true,
        false,
        &[(0, 0..3, CASE_TEXT), (0, 5..8, CASE_TEXT)],
    ),
    (true, true, true, &[(0, 0..3, CASE_TEXT)]),
];

#[test]
fn metacharacters_are_literal_only_when_regex_is_disabled() -> Result<(), SearchError> {
    let literal = WorkspaceContentQuery::compile("a.b", WorkspaceContentOptions::new())?;
    let regex =
        WorkspaceContentQuery::compile("a.b", WorkspaceContentOptions::new().with_regex(true))?;
    assert_matches(&literal, "a.b axb a+b", 10, &[(0, 0..3, "a.b axb a+b")]);
    assert_matches(
        &regex,
        "a.b axb a+b",
        10,
        &[
            (0, 0..3, "a.b axb a+b"),
            (0, 4..7, "a.b axb a+b"),
            (0, 8..11, "a.b axb a+b"),
        ],
    );
    Ok(())
}

#[test]
fn all_eight_case_word_regex_combinations_have_fixed_ranges() -> Result<(), SearchError> {
    for (regex, case_sensitive, whole_word, expected) in CASES {
        let options = WorkspaceContentOptions::new()
            .with_case_sensitive(case_sensitive)
            .with_whole_word(whole_word)
            .with_regex(regex);
        let query = WorkspaceContentQuery::compile("cat", options)?;
        assert_matches(&query, CASE_TEXT, 10, expected);
    }
    Ok(())
}

#[test]
fn whole_word_alternation_is_not_grouped() -> Result<(), SearchError> {
    let options = WorkspaceContentOptions::new()
        .with_regex(true)
        .with_whole_word(true);
    let query = WorkspaceContentQuery::compile("foo|bar", options)?;
    assert_matches(
        &query,
        "fooX xbar",
        10,
        &[(0, 0..3, "fooX xbar"), (0, 6..9, "fooX xbar")],
    );
    Ok(())
}

#[test]
fn invalid_regex_returns_typed_search_error() {
    for pattern in ["(", "(?=x)"] {
        let result = WorkspaceContentQuery::compile(
            pattern,
            WorkspaceContentOptions::new().with_regex(true),
        );
        assert!(matches!(result, Err(SearchError::Regex(_))), "{pattern}");
    }
}

#[test]
fn allow_noise_is_suppressed_unless_query_mentions_allow() -> Result<(), SearchError> {
    let text = "#[allow(dead_code)] needle\nneedle";
    let ordinary = WorkspaceContentQuery::compile("needle", WorkspaceContentOptions::new())?;
    assert_matches(&ordinary, text, 10, &[(1, 0..6, "needle")]);

    let allow = WorkspaceContentQuery::compile("allow", WorkspaceContentOptions::new())?;
    assert_matches(&allow, text, 10, &[(0, 2..7, "#[allow(dead_code)] needle")]);
    Ok(())
}

#[test]
fn uppercase_query_lifts_noise_filter_independently_of_case_matching() -> Result<(), SearchError> {
    let text = "#[allow(dead_code)] ALLOW\nALLOW";
    let insensitive = WorkspaceContentQuery::compile("ALLOW", WorkspaceContentOptions::new())?;
    assert_matches(
        &insensitive,
        text,
        10,
        &[
            (0, 2..7, "#[allow(dead_code)] ALLOW"),
            (0, 20..25, "#[allow(dead_code)] ALLOW"),
            (1, 0..5, "ALLOW"),
        ],
    );
    let sensitive = WorkspaceContentQuery::compile(
        "ALLOW",
        WorkspaceContentOptions::new().with_case_sensitive(true),
    )?;
    assert_matches(
        &sensitive,
        text,
        10,
        &[(0, 20..25, "#[allow(dead_code)] ALLOW"), (1, 0..5, "ALLOW")],
    );
    Ok(())
}

#[test]
fn noise_exemption_depends_on_query_spelling_not_regex_meaning() -> Result<(), SearchError> {
    let query =
        WorkspaceContentQuery::compile("a[l]low", WorkspaceContentOptions::new().with_regex(true))?;
    assert_matches(
        &query,
        "#[allow(dead_code)]\nallow",
        10,
        &[(1, 0..5, "allow")],
    );
    Ok(())
}
