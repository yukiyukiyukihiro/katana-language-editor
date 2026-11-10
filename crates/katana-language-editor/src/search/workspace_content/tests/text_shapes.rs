use super::assert_matches;
use crate::search::SearchError;
use crate::search::workspace_content::{WorkspaceContentOptions, WorkspaceContentQuery};

#[test]
fn byte_ranges_preserve_japanese_and_emoji_variation_selector() -> Result<(), SearchError> {
    let star = WorkspaceContentQuery::compile("⭐️", WorkspaceContentOptions::new())?;
    assert_matches(&star, "日本⭐️語", 10, &[(0, 6..12, "日本⭐️語")]);
    let japanese = WorkspaceContentQuery::compile("日本", WorkspaceContentOptions::new())?;
    assert_matches(&japanese, "日本⭐️語", 10, &[(0, 0..6, "日本⭐️語")]);
    Ok(())
}

#[test]
fn whole_word_respects_vs16_and_line_boundaries() -> Result<(), SearchError> {
    let text = "x\u{fe0f} x\r\nx\n";
    let literal = WorkspaceContentQuery::compile("x", WorkspaceContentOptions::new())?;
    assert_matches(
        &literal,
        text,
        10,
        &[
            (0, 0..1, "x\u{fe0f} x"),
            (0, 5..6, "x\u{fe0f} x"),
            (1, 0..1, "x"),
        ],
    );
    for regex in [false, true] {
        let word = WorkspaceContentQuery::compile(
            "x",
            WorkspaceContentOptions::new()
                .with_whole_word(true)
                .with_regex(regex),
        )?;
        assert_matches(&word, text, 10, &[(0, 5..6, "x\u{fe0f} x"), (1, 0..1, "x")]);
    }
    Ok(())
}

#[test]
fn raw_url_html_and_code_fence_are_searched_as_text() -> Result<(), SearchError> {
    let text = "https://example.test/a?x=1\n<strong>needle</strong>\n```rust\nneedle\n```";
    let needle = WorkspaceContentQuery::compile("needle", WorkspaceContentOptions::new())?;
    assert_matches(
        &needle,
        text,
        10,
        &[(1, 8..14, "<strong>needle</strong>"), (3, 0..6, "needle")],
    );
    let url = WorkspaceContentQuery::compile("?x=1", WorkspaceContentOptions::new())?;
    assert_matches(&url, text, 10, &[(0, 22..26, "https://example.test/a?x=1")]);
    let fence = WorkspaceContentQuery::compile("```", WorkspaceContentOptions::new())?;
    assert_matches(&fence, text, 10, &[(2, 0..3, "```rust"), (4, 0..3, "```")]);
    Ok(())
}

#[test]
fn multiline_regex_does_not_cross_line_boundaries() -> Result<(), SearchError> {
    for pattern in [r"first\nsecond", r"first\r?\nsecond", "(?s)first.*second"] {
        let query = WorkspaceContentQuery::compile(
            pattern,
            WorkspaceContentOptions::new().with_regex(true),
        )?;
        assert_matches(&query, "first\nsecond", 10, &[]);
        assert_matches(&query, "first\r\nsecond", 10, &[]);
    }
    let literal = WorkspaceContentQuery::compile("first\nsecond", WorkspaceContentOptions::new())?;
    assert_matches(&literal, "first\nsecond", 10, &[]);
    Ok(())
}
