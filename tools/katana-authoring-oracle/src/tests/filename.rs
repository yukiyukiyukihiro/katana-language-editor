/* WHY: 公開collect_matchesだけを比較し、private parserやproduction host/UIの証明にしない。 */
use std::error::Error;

mod adapter;
mod cases;
mod contracts;
mod fixture;

type TestResult<T> = Result<T, Box<dyn Error>>;

#[test]
fn all_eight_options_match_actual_fixed_filename_collector() -> TestResult<()> {
    let root = fixture::root();
    let tree = fixture::tree(&root);
    let mut comparisons = 0;
    for query in cases::QUERIES {
        for filters in cases::FILTERS {
            let case = adapter::Case::new(query, filters.0, filters.1)?;
            comparisons += compare_options(&case, &root, &tree);
        }
    }
    assert_eq!(comparisons, 1_536);
    Ok(())
}

fn compare_options(
    case: &adapter::Case<'_>,
    root: &std::path::Path,
    tree: &[katana_core::workspace::TreeEntry],
) -> usize {
    for bits in 0..8 {
        case.compare(tree, root, bits);
    }
    8
}
