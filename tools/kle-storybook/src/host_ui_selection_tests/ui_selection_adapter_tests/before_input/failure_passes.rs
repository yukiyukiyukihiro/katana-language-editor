#![cfg(test)]

use super::TestResult;

pub(super) fn assert_failed_passes<T, E: std::fmt::Debug>(
    results: Vec<Result<T, E>>,
    completed: usize,
    mut verify: impl FnMut(&E) -> TestResult,
) -> TestResult {
    let expected = results.len();
    assert!(expected > 0, "Context completed zero passes");
    for result in &results {
        verify(result.as_ref().err().ok_or("expected a failed pass")?)?;
    }
    let failure = crate::test_support_frame_results::finish(results, completed)
        .err()
        .ok_or("expected failed passes")?;
    assert_eq!(failure.recorded(), expected);
    assert_eq!(failure.completed(), expected);
    assert_eq!(failure.errors().len(), expected);
    Ok(())
}
