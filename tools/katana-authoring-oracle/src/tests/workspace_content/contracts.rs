use std::{fs, io};

use katana_language_editor::search::SearchError;

use super::TestResult;
use super::adapter::{Hit, assert_matches, compare, options, reference, translated};
use super::fixture::with_fixture;

fn assert_candidate_contract(candidates: &[std::path::PathBuf], root: &std::path::Path) {
    let names = [
        "z.md",
        "shapes/space.md",
        "shapes/newlines.md",
        "shapes/empty.md",
        "shapes/crlf.md",
        "nested/b.markdown",
        "a.MD",
        "01-invalid.md",
        "00-deleted.md",
    ];
    assert_eq!(candidates, names.map(|name| root.join(name)));
    assert!(candidates.windows(2).all(|pair| pair[0] > pair[1]));
}

fn assert_candidate_comparisons(
    comparisons: &[super::adapter::Comparison],
    root: &std::path::Path,
) {
    assert_matches(comparisons);
    assert!(!comparisons[0].actual.is_empty());
    for comparison in &comparisons[1..] {
        assert!(comparison.actual.is_empty());
    }
    assert!(comparisons[0].actual.iter().all(|hit| {
        hit.0 != root.join("01-invalid.md")
            && hit.0 != root.join("02-ignored.txt")
            && hit.0 != root.join("outside.md")
    }));
}

#[test]
fn real_tree_candidates_are_reversed_and_unreadable_or_unlisted_files_do_not_match()
-> TestResult<()> {
    let (candidates, root, comparisons, invalid_utf8, deleted_missing) = with_fixture(|fixture| {
        let workspace = &fixture.workspace;
        let comparisons = ["needle", "nonmarkdown-only", "outside-only", "deleted-only"]
            .into_iter()
            .map(|query| compare(workspace, query, options(0), usize::MAX))
            .collect::<TestResult<Vec<_>>>()?;
        Ok((
            workspace.collect_all_markdown_file_paths(),
            workspace.root.clone(),
            comparisons,
            fs::read_to_string(workspace.root.join("01-invalid.md"))
                .err()
                .map(|error| error.kind()),
            !workspace.root.join("00-deleted.md").try_exists()?,
        ))
    })?;
    assert_candidate_contract(&candidates, &root);
    assert_eq!(invalid_utf8, Some(io::ErrorKind::InvalidData));
    assert!(deleted_missing);
    assert_candidate_comparisons(&comparisons, &root);
    Ok(())
}

type InvalidObservation = (&'static str, u8, Result<Vec<Hit>, SearchError>, Vec<Hit>);

fn invalid_observations(fixture: &super::fixture::Fixture) -> Vec<InvalidObservation> {
    let mut observations = Vec::new();
    for bits in [4, 5, 6, 7] {
        for query in ["[", "(", "[a-"] {
            observations.push((
                query,
                bits,
                translated(&fixture.workspace, query, options(bits), 50),
                reference(&fixture.workspace, query, options(bits), 50),
            ));
        }
    }
    observations
}

#[test]
fn invalid_regex_has_explicit_core_error_and_reference_empty_contracts() -> TestResult<()> {
    let observations = with_fixture(|fixture| Ok(invalid_observations(fixture)))?;
    assert_eq!(observations.len(), 12);
    for (query, bits, actual, expected) in observations {
        assert!(
            matches!(actual, Err(SearchError::Regex(_error))),
            "{query:?}, {bits}"
        );
        assert!(expected.is_empty(), "{query:?}, {bits}");
    }
    Ok(())
}

#[test]
fn literal_metacharacters_use_reference_escaping() -> TestResult<()> {
    let comparisons = with_fixture(|fixture| {
        ["a.b", "[x]", "(cat|dog)", ".*", "+?", "^$", "\\"]
            .into_iter()
            .map(|query| compare(&fixture.workspace, query, options(1), 50))
            .collect::<TestResult<Vec<_>>>()
    })?;
    assert_matches(&comparisons);
    let counts: Vec<usize> = comparisons
        .iter()
        .map(|comparison| comparison.actual.len())
        .collect();
    assert_eq!(counts, [2, 1, 1, 1, 1, 1, 1]);
    Ok(())
}

#[test]
fn whole_word_alternation_retains_reference_non_grouped_boundaries() -> TestResult<()> {
    let comparison =
        with_fixture(|fixture| compare(&fixture.workspace, "cat|dog", options(7), 50))?;
    assert_matches(std::slice::from_ref(&comparison));
    let matched: Vec<&str> = comparison
        .actual
        .iter()
        .map(|hit| &hit.3[hit.2.clone()])
        .collect();
    assert_eq!(matched, ["cat", "cat", "dog", "dog", "cat", "dog"]);
    assert!(
        comparison
            .actual
            .iter()
            .any(|hit| { hit.3 == "bobcat catfish cat dog hotdog" && hit.2 == (7..10) })
    );
    Ok(())
}
