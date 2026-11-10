use super::super::checkpoint::Checkpoint;
use super::support::{Operation, assert_layout, assert_queue, capture, closed_slots, loaded};
use super::{TestResult, TextDocumentRegistry, with_fs};

const ACTIVE_STATE_COUNT: usize = 3;
const RAW: [Option<usize>; ACTIVE_STATE_COUNT] = [None, Some(0), Some(usize::MAX)];
const CLEARED: [Option<usize>; ACTIVE_STATE_COUNT] = [None, None, None];
const SELECTED: [Option<usize>; ACTIVE_STATE_COUNT] = [Some(0), Some(0), Some(0)];
const ALL_KEEP: [Option<usize>; ACTIVE_STATE_COUNT] = [None, Some(0), Some(0)];
type EmptyRow = (Operation, usize, [Option<usize>; ACTIVE_STATE_COUNT]);
type SingleRow = (
    Operation,
    usize,
    bool,
    bool,
    [Option<usize>; ACTIVE_STATE_COUNT],
);

const EMPTY: &[EmptyRow] = &[
    (Operation::Other, 0, RAW),
    (Operation::Other, usize::MAX, RAW),
    (Operation::All, 0, CLEARED),
    (Operation::Right, 0, RAW),
    (Operation::Right, usize::MAX, RAW),
    (Operation::Left, 0, RAW),
    (Operation::Left, usize::MAX, RAW),
];

const SINGLE: &[SingleRow] = &[
    (Operation::Other, 0, false, true, SELECTED),
    (Operation::Other, 0, true, true, SELECTED),
    (Operation::Other, 1, false, true, RAW),
    (Operation::Other, 1, true, true, RAW),
    (Operation::Other, usize::MAX, false, true, RAW),
    (Operation::Other, usize::MAX, true, true, RAW),
    (Operation::All, 0, false, false, CLEARED),
    (Operation::All, 0, true, true, ALL_KEEP),
    (Operation::Right, 0, false, true, RAW),
    (Operation::Right, 0, true, true, RAW),
    (Operation::Right, 1, false, true, RAW),
    (Operation::Right, 1, true, true, RAW),
    (Operation::Right, usize::MAX, false, true, RAW),
    (Operation::Right, usize::MAX, true, true, RAW),
    (Operation::Left, 0, false, true, RAW),
    (Operation::Left, 0, true, true, RAW),
    (Operation::Left, 1, false, false, RAW),
    (Operation::Left, 1, true, true, RAW),
    (Operation::Left, usize::MAX, false, false, RAW),
    (Operation::Left, usize::MAX, true, true, RAW),
];

#[test]
fn empty_literal_table_keeps_invalid_some_distinct_from_none() -> TestResult {
    with_fs(|root| {
        for &(operation, index, expected) in EMPTY {
            for (column, old) in RAW.into_iter().enumerate() {
                let mut registry = TextDocumentRegistry::new();
                registry.active = old;
                registry.push_recently_closed(root.join("old"), true);
                registry.push_recently_closed(root.join("old"), false);
                let before = Checkpoint::capture(&registry)?;
                operation.apply(&mut registry, index);
                assert_layout(&registry, &[], &[], expected[column])?;
                before.assert_queue_unchanged(&registry);
                if matches!(operation, Operation::Other) {
                    before.assert_unchanged(&registry)?;
                }
            }
        }
        Ok(())
    })
}

#[test]
fn singleton_literal_table_defines_all_60_inputs() -> TestResult {
    with_fs(|root| {
        let mut cases = 0;
        for &(operation, index, pin, keep, expected) in SINGLE {
            for (column, old) in RAW.into_iter().enumerate() {
                let mut registry = loaded(root, &["only"], &[])?;
                registry.records[0].is_pinned = pin;
                registry.active = old;
                let before = capture(&registry)?;
                operation.apply(&mut registry, index);
                let slots: &[usize] = if keep { &[0] } else { &[] };
                assert_layout(&registry, &before, slots, expected[column])?;
                let closed: &[usize] = if keep { &[] } else { &[0] };
                assert_queue(&registry, &closed_slots(&before, closed));
                cases += 1;
            }
        }
        assert_eq!(cases, 60);
        Ok(())
    })
}
