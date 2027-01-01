use super::pin::prepare_history;
use super::support::{assert_layout, assert_queue, four_documents};
use super::{Checkpoint, TestResult, with_fs};
use std::path::Path;

const ORDER: [usize; 4] = [2, 0, 1, 3];
const CLOSED: [(&str, bool); 4] = [
    ("C.md", true),
    ("A.md", false),
    ("B.md", false),
    ("D.md", false),
];
const ACTIVE: [[usize; 4]; 4] = [[0, 2, 2, 2], [1, 2, 0, 0], [3, 3, 0, 1], [3, 3, 3, 1]];
const REMAINING: [&[(usize, bool)]; 4] = [
    &[(0, false), (1, false), (3, false)],
    &[(2, true), (1, false), (3, false)],
    &[(2, true), (0, false), (3, false)],
    &[(2, true), (0, false), (1, false)],
];

#[test]
fn pin_sorted_close_matches_all_literal_active_and_removed_pin_cases() -> TestResult {
    for (active_index, row) in ACTIVE.iter().enumerate() {
        for (closed_index, expected) in row.iter().enumerate() {
            with_fs(|root| assert_case(root, active_index, closed_index, *expected))?;
        }
    }
    Ok(())
}

fn assert_case(
    root: &Path,
    active_index: usize,
    closed_index: usize,
    expected_active: usize,
) -> TestResult {
    let (mut registry, paths) = four_documents(root)?;
    prepare_history(&mut registry, &paths)?;
    assert_eq!(registry.toggle_pin(2), Some(true));
    registry.activate_text(&paths[ORDER[active_index]], false)?;
    let before = Checkpoint::capture(&registry)?;
    let closed = paths[ORDER[closed_index]].clone();
    assert_eq!(registry.force_close(closed_index), Some(closed));
    assert_layout(&registry, &paths, REMAINING[closed_index], expected_active);
    assert_queue(&registry, root, &[CLOSED[closed_index]]);
    before.assert_retained_content(&registry)
}
