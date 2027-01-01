#![cfg(test)]

use super::super::Relation;
use super::fixture::{self, Case};
use crate::source_closure::canonical_leaf_binding::CanonicalLeafBindingEvidence;

pub(super) fn claims(
    case: &Case<'_>,
    population: usize,
    expected: &str,
    mutate: impl FnOnce(&mut Vec<Relation>) -> Result<usize, String>,
) -> Result<(), String> {
    fixture::baseline(case)?;
    let mut changed = case.reference.branch_links.rows.clone();
    assert_eq!(
        mutate(&mut changed)?,
        population,
        "exact declared mutation population"
    );
    assert_ne!(
        changed, case.reference.branch_links.rows,
        "non-noop mutation"
    );
    let original = &case.reference.branch_links.rows;
    let changed_population = observed_population(&changed, original);
    assert_eq!(
        changed_population, population,
        "observed mutation population"
    );
    error(
        case.reference
            .branch_links
            .validate(&case.fixture.binding, &changed),
        expected,
    )
}

fn observed_population(changed: &[Relation], original: &[Relation]) -> usize {
    if changed.len() == original.len() {
        changed
            .iter()
            .zip(original)
            .filter(|(left, right)| left != right)
            .count()
    } else {
        changed.len().abs_diff(original.len())
    }
}

pub(super) fn error<T>(result: Result<T, String>, expected: &str) -> Result<(), String> {
    let actual = result.err().ok_or("negative unexpectedly accepted")?;
    assert!(
        actual.contains(expected),
        "expected {expected:?}; got {actual:?}"
    );
    Ok(())
}

pub(super) fn binding(
    case: &Case<'_>,
    expected: &str,
    mutate: impl FnOnce(&mut CanonicalLeafBindingEvidence) -> Result<(), String>,
) -> Result<(), String> {
    fixture::baseline(case)?;
    let mut changed = case.fixture.binding.clone();
    mutate(&mut changed)?;
    assert_ne!(
        super::oracle::encode(&changed)?,
        super::oracle::encode(&case.fixture.binding)?
    );
    error(
        changed.validate_with_context(
            &case.fixture.source,
            &case.fixture.branches,
            &case.fixture.source_bytes,
            case.context,
        ),
        expected,
    )
}
