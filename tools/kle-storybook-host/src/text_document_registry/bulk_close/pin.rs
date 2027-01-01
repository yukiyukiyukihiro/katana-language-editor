use super::support::{
    NAMES, Operation, assert_active_slot, assert_all_rc, assert_layout, assert_queue, capture,
    closed_slots, loaded,
};
use super::{TestResult, with_fs};

type Row = (Operation, &'static [usize], Option<usize>, &'static [usize]);
const SORTED: [(usize, bool); 4] = [(1, true), (3, true), (0, false), (2, false)];

const ROWS: &[Row] = &[
    (Operation::Other, &[0, 1, 2], Some(2), &[3]),
    (Operation::All, &[0, 1], Some(0), &[2, 3]),
    (Operation::Right, &[0, 1, 2], Some(1), &[3]),
    (Operation::Left, &[0, 1, 2, 3], Some(1), &[]),
];

#[test]
fn public_toggle_sort_then_bulk_follows_literal_post_sort_positions() -> TestResult {
    with_fs(|root| {
        for &(operation, kept, active, closed) in ROWS {
            let mut registry = loaded(root, NAMES, &[])?;
            let original = capture(&registry)?;
            assert_eq!(registry.toggle_pin(1), Some(true));
            assert_eq!(registry.active, Some(3));
            assert_active_slot(&registry, &original, 3)?;
            assert_eq!(registry.toggle_pin(3), Some(true));
            let before = capture(&registry)?;
            for (actual, (slot, pin)) in before.iter().zip(SORTED) {
                assert_eq!(actual.path.as_os_str(), original[slot].path.as_os_str());
                assert_eq!(actual.state, original[slot].state);
                assert_eq!(actual.pinned, pin);
                assert_all_rc(&actual.host, &original[slot].host);
            }
            assert_eq!(registry.active, Some(1));
            assert_active_slot(&registry, &original, 3)?;
            operation.apply(&mut registry, 2);
            assert_layout(&registry, &before, kept, active)?;
            assert_queue(&registry, &closed_slots(&before, closed));
        }
        Ok(())
    })
}
