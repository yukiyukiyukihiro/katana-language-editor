use super::TestResult;
use super::adapter::{Comparison, assert_matches, compare, options, reference};
use super::fixture::with_fixture;

fn assert_global_limit_contract(
    full: &[super::adapter::Hit],
    comparisons: &[Comparison],
    first_file_count: usize,
) {
    assert_eq!(first_file_count, 3);
    assert!(full.len() > 50);
    assert!(full.windows(2).all(|pair| pair[0].0 <= pair[1].0));
    assert_matches(comparisons);
    for comparison in comparisons {
        assert_eq!(comparison.actual, full[..comparison.actual.len()]);
    }
}

#[test]
fn global_limits_preserve_sorted_prefix_across_file_boundaries() -> TestResult<()> {
    let (full, comparisons, first_file_count) = with_fixture(|fixture| {
        let full = reference(&fixture.workspace, "needle", options(0), usize::MAX);
        let first_path = fixture.workspace.root.join("a.MD");
        let first_file_count = full.iter().filter(|hit| hit.0 == first_path).count();
        let limits = [
            0,
            1,
            first_file_count.saturating_sub(1),
            first_file_count,
            first_file_count + 1,
            49,
            50,
            51,
            full.len(),
            full.len() + 1,
        ];
        let comparisons = limits
            .into_iter()
            .map(|limit| compare(&fixture.workspace, "needle", options(0), limit))
            .collect::<TestResult<Vec<_>>>()?;
        Ok((full, comparisons, first_file_count))
    })?;
    assert_global_limit_contract(&full, &comparisons, first_file_count);
    Ok(())
}

fn zero_width_comparisons(fixture: &super::fixture::Fixture) -> TestResult<Vec<Comparison>> {
    let mut comparisons = Vec::new();
    for query in ["^", "$", r"\b", "a*"] {
        for limit in [0, 1, 50, usize::MAX] {
            comparisons.push(compare(&fixture.workspace, query, options(4), limit)?);
        }
    }
    Ok(comparisons)
}

#[test]
fn zero_width_regex_preserves_utf8_boundaries_and_global_limit() -> TestResult<()> {
    let comparisons = with_fixture(zero_width_comparisons)?;
    assert_matches(&comparisons);
    assert!(
        comparisons
            .iter()
            .any(|comparison| { comparison.actual.iter().any(|hit| hit.2.is_empty()) })
    );
    for hit in comparisons.iter().flat_map(|comparison| &comparison.actual) {
        assert!(hit.3.is_char_boundary(hit.2.start));
        assert!(hit.3.is_char_boundary(hit.2.end));
    }
    Ok(())
}
