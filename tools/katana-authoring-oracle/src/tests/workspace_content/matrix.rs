use super::TestResult;
use super::adapter::{Comparison, assert_matches, compare, options};
use super::fixture::with_fixture;

const QUERIES: &[&str] = &[
    "needle",
    "Needle",
    "a.b",
    "[x]",
    "(cat|dog)",
    "cat|dog",
    ".*",
    "^",
    "$",
    r"\b",
    "日本語",
    "⭐️",
    "allow",
    "ALLOW",
    "https://",
    "<div",
    "```",
    "",
    " ",
    "  ",
    "\t",
    "\n",
    "needle\nneedle",
    r"needle\nneedle",
    r"(?m)^needle$",
    r"\r$",
];
const LIMITS: [usize; 5] = [0, 1, 3, 50, usize::MAX];

fn compare_limits(
    fixture: &super::fixture::Fixture,
    query: &str,
    bits: u8,
) -> TestResult<Vec<Comparison>> {
    LIMITS
        .into_iter()
        .map(|limit| compare(&fixture.workspace, query, options(bits), limit))
        .collect()
}

fn compare_queries(fixture: &super::fixture::Fixture, bits: u8) -> TestResult<Vec<Comparison>> {
    let mut comparisons = Vec::new();
    for query in QUERIES {
        comparisons.extend(compare_limits(fixture, query, bits)?);
    }
    Ok(comparisons)
}

#[test]
fn every_option_combination_matches_actual_fixed_reference_on_owned_tempfs() -> TestResult<()> {
    let comparisons = with_fixture(|fixture| {
        let mut comparisons = Vec::new();
        for bits in 0..8 {
            comparisons.extend(compare_queries(fixture, bits)?);
        }
        Ok(comparisons)
    })?;
    assert_eq!(comparisons.len(), 8 * QUERIES.len() * LIMITS.len());
    assert_matches(&comparisons);
    Ok(())
}
