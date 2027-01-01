use super::assert_matches;
use crate::search::SearchError;
use crate::search::workspace_content::{WorkspaceContentOptions, WorkspaceContentQuery};

#[test]
fn empty_and_whitespace_queries_are_distinct() -> Result<(), SearchError> {
    let empty = WorkspaceContentQuery::compile("", WorkspaceContentOptions::new())?;
    assert_matches(&empty, "anything", 10, &[]);

    let whitespace = WorkspaceContentQuery::compile(" ", WorkspaceContentOptions::new())?;
    assert_matches(&whitespace, "a b", 10, &[(0, 1..2, "a b")]);
    Ok(())
}

#[test]
fn empty_regex_query_does_not_act_as_nonempty_zero_width_regex() -> Result<(), SearchError> {
    let options = WorkspaceContentOptions::new().with_regex(true);
    let empty = WorkspaceContentQuery::compile("", options)?;
    assert_matches(&empty, "A\n\nB\n", 10, &[]);
    assert_matches(&empty, "", 10, &[]);

    let zero = WorkspaceContentQuery::compile("^", options)?;
    assert_matches(
        &zero,
        "A\n\nB\n",
        10,
        &[(0, 0..0, "A"), (1, 0..0, ""), (2, 0..0, "B")],
    );
    assert_matches(&zero, "A\n\nB\n", 2, &[(0, 0..0, "A"), (1, 0..0, "")]);
    assert_matches(&zero, "A\n\nB\n", 0, &[]);
    assert_matches(&zero, "", 10, &[]);
    assert_matches(&zero, "\n", 10, &[(0, 0..0, "")]);
    Ok(())
}

#[test]
fn result_limit_is_global_and_preserves_match_order() -> Result<(), SearchError> {
    let query = WorkspaceContentQuery::compile("x", WorkspaceContentOptions::new())?;
    assert_matches(&query, "xx\nx", 0, &[]);
    assert_matches(&query, "xx\nx", 1, &[(0, 0..1, "xx")]);
    assert_matches(&query, "xx\nx", 2, &[(0, 0..1, "xx"), (0, 1..2, "xx")]);
    assert_matches(
        &query,
        "xx\nx",
        3,
        &[(0, 0..1, "xx"), (0, 1..2, "xx"), (1, 0..1, "x")],
    );
    assert_matches(
        &query,
        "xx\nx",
        usize::MAX,
        &[(0, 0..1, "xx"), (0, 1..2, "xx"), (1, 0..1, "x")],
    );
    Ok(())
}

#[test]
fn lines_preserve_empty_lines_crlf_and_drop_terminal_newline() -> Result<(), SearchError> {
    let query = WorkspaceContentQuery::compile("x", WorkspaceContentOptions::new())?;
    assert_matches(
        &query,
        "x\r\n\r\nx\n",
        10,
        &[(0, 0..1, "x"), (2, 0..1, "x")],
    );
    assert_matches(&query, "x\r", 10, &[(0, 0..1, "x\r")]);

    let empty_line =
        WorkspaceContentQuery::compile("^$", WorkspaceContentOptions::new().with_regex(true))?;
    assert_matches(&empty_line, "x\r\n\r\nx\n", 10, &[(1, 0..0, "")]);
    assert_matches(&empty_line, "x\n", 10, &[]);
    Ok(())
}

#[test]
fn compiled_query_is_reusable_without_retaining_results_or_limit() -> Result<(), SearchError> {
    let query = WorkspaceContentQuery::compile("x", WorkspaceContentOptions::new())?;
    assert_matches(&query, "xx", 1, &[(0, 0..1, "xx")]);
    assert_matches(&query, "", 10, &[]);
    assert_matches(&query, "#[allow(dead_code)] x", 10, &[]);
    assert_matches(&query, "\nx", 10, &[(1, 0..1, "x")]);
    assert_matches(&query, "xx", 10, &[(0, 0..1, "xx"), (0, 1..2, "xx")]);
    Ok(())
}
