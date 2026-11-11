use super::TestResult;
use super::adapter::{assert_matches, compare, options};
use super::fixture::with_fixture;

fn assert_crlf_star_range(star: &[&super::adapter::Hit]) {
    assert_eq!(star.len(), 1);
    assert_eq!(star[0].1, 0);
    assert_eq!(star[0].2, 9..15);
    assert_eq!(star[0].3, "日本語⭐️ needle");
}

fn assert_crlf_needle_ranges(needle: &[&super::adapter::Hit]) {
    assert_eq!(needle.len(), 2);
    assert_eq!((needle[0].1, needle[0].2.clone()), (0, 16..22));
    assert_eq!((needle[1].1, needle[1].2.clone()), (2, 0..6));
}

#[test]
fn raw_url_html_and_code_are_not_markdown_normalized() -> TestResult<()> {
    let comparisons = with_fixture(|fixture| {
        [
            "https://example.test/needle?q=a.b",
            "<div",
            "```",
            "let needle",
        ]
        .into_iter()
        .map(|query| compare(&fixture.workspace, query, options(1), 50))
        .collect::<TestResult<Vec<_>>>()
    })?;
    assert_matches(&comparisons);
    for comparison in comparisons {
        assert!(!comparison.actual.is_empty());
        assert!(
            comparison
                .actual
                .iter()
                .all(|hit| hit.0.ends_with("nested/b.markdown"))
        );
    }
    Ok(())
}

#[test]
fn noise_is_skipped_unless_query_contains_allow_case_insensitively() -> TestResult<()> {
    let comparisons = with_fixture(|fixture| {
        ["needle", "allow", "ALLOW"]
            .into_iter()
            .map(|query| compare(&fixture.workspace, query, options(1), usize::MAX))
            .collect::<TestResult<Vec<_>>>()
    })?;
    assert_matches(&comparisons);
    assert!(
        comparisons[0]
            .actual
            .iter()
            .all(|hit| !hit.3.contains("#[allow("))
    );
    for comparison in &comparisons[1..] {
        assert!(!comparison.actual.is_empty());
        assert!(
            comparison
                .actual
                .iter()
                .all(|hit| hit.3.contains("#[allow("))
        );
    }
    Ok(())
}

#[test]
fn crlf_unicode_ranges_are_line_local_utf8_bytes_without_terminators() -> TestResult<()> {
    let (root, comparisons) = with_fixture(|fixture| {
        let comparisons = ["日本語", "⭐️", "needle"]
            .into_iter()
            .map(|query| compare(&fixture.workspace, query, options(1), usize::MAX))
            .collect::<TestResult<Vec<_>>>()?;
        Ok((fixture.workspace.root.clone(), comparisons))
    })?;
    assert_matches(&comparisons);
    let star = comparisons[1]
        .actual
        .iter()
        .filter(|hit| hit.0 == root.join("shapes/crlf.md"))
        .collect::<Vec<_>>();
    assert_crlf_star_range(&star);
    let needle = comparisons[2]
        .actual
        .iter()
        .filter(|hit| hit.0 == root.join("shapes/crlf.md"))
        .collect::<Vec<_>>();
    assert_crlf_needle_ranges(&needle);
    assert!(
        comparisons
            .iter()
            .flat_map(|comparison| &comparison.actual)
            .all(|hit| { !hit.3.contains('\r') && !hit.3.contains('\n') })
    );
    Ok(())
}

#[test]
fn empty_whitespace_blank_lines_and_multiline_queries_match_reference() -> TestResult<()> {
    let (root, comparisons) = with_fixture(|fixture| {
        let comparisons = [
            "",
            " ",
            "  ",
            "\t",
            "needle\nneedle",
            r"needle\nneedle",
            "^$",
        ]
        .into_iter()
        .map(|query| compare(&fixture.workspace, query, options(4), usize::MAX))
        .collect::<TestResult<Vec<_>>>()?;
        Ok((fixture.workspace.root.clone(), comparisons))
    })?;
    assert_blank_line_contract(&root, &comparisons);
    Ok(())
}

fn assert_blank_line_contract(root: &std::path::Path, comparisons: &[super::adapter::Comparison]) {
    assert_matches(comparisons);
    for index in [0, 4, 5] {
        assert!(comparisons[index].actual.is_empty());
    }
    for comparison in &comparisons[1..4] {
        assert!(
            comparison
                .actual
                .iter()
                .any(|hit| hit.0 == root.join("shapes/space.md"))
        );
    }
    let blank_lines = comparisons[6]
        .actual
        .iter()
        .filter(|hit| hit.0 == root.join("shapes/newlines.md"))
        .map(|hit| hit.1)
        .collect::<Vec<_>>();
    assert_eq!(blank_lines, [0, 1, 3]);
    assert!(
        comparisons
            .iter()
            .flat_map(|comparison| &comparison.actual)
            .all(|hit| { hit.0 != root.join("shapes/empty.md") })
    );
}
