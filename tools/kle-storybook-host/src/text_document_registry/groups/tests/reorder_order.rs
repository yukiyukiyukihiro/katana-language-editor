use super::{TestResult, TextTabGroups, disk, fixture, layout, with_fs};
use std::path::Path;

const MASK_ORDER: [[usize; 4]; 16] = [
    [1, 2, 3, 0],
    [0, 1, 2, 3],
    [1, 2, 3, 0],
    [1, 0, 2, 3],
    [2, 1, 3, 0],
    [2, 0, 1, 3],
    [1, 2, 3, 0],
    [1, 2, 0, 3],
    [3, 1, 2, 0],
    [3, 0, 1, 2],
    [1, 3, 2, 0],
    [1, 3, 0, 2],
    [2, 3, 1, 0],
    [2, 3, 0, 1],
    [1, 2, 3, 0],
    [1, 2, 3, 0],
];
const MASK_ACTIVE: [usize; 16] = [0, 1, 0, 0, 1, 2, 0, 0, 1, 2, 0, 0, 2, 3, 0, 0];

type PinnedActiveRow = (usize, usize, Option<usize>, Option<usize>);

const PINNED_ACTIVE: &[PinnedActiveRow] = &[
    (0, 4, Some(0), Some(3)),
    (0, 4, None, None),
    (0, 4, Some(4), Some(4)),
    (0, 4, Some(usize::MAX), Some(usize::MAX)),
    (1, 1, Some(0), Some(2)),
    (1, 1, None, None),
    (1, 1, Some(4), Some(4)),
    (1, 1, Some(usize::MAX), Some(usize::MAX)),
];

#[test]
fn eleven_insertion_and_stable_pin_rows() -> TestResult {
    with_fs(|root| {
        for (pins, from, to, slots, active) in [
            ([false, false, false, false], 0, 0, [0, 1, 2, 3], 1),
            ([false, false, false, false], 0, 1, [0, 1, 2, 3], 1),
            ([false, false, false, false], 0, 2, [1, 0, 2, 3], 0),
            ([false, false, false, false], 0, 4, [1, 2, 3, 0], 0),
            ([false, false, false, false], 3, 0, [3, 0, 1, 2], 2),
            ([false, false, false, false], 1, 3, [0, 2, 1, 3], 2),
            ([false, false, false, false], 2, 1, [0, 2, 1, 3], 2),
            ([false, true, false, true], 0, 4, [1, 3, 2, 0], 0),
            ([false, true, false, true], 1, 1, [1, 3, 0, 2], 0),
            ([true, true, false, false], 0, 4, [1, 0, 2, 3], 0),
            ([true, true, false, false], 3, 0, [0, 1, 3, 2], 1),
        ] {
            let (mut registry, paths) = fixture(root)?;
            for (record, pin) in registry.records.iter_mut().zip(pins) {
                record.is_pinned = pin;
            }
            let saved = super::super::support::capture(&registry)?;
            TextTabGroups::new(vec![]).reorder_document(&mut registry, from, to, None)?;
            layout(&registry, &saved, &slots, Some(active))?;
            disk(&paths)?;
        }
        Ok(())
    })
}

#[test]
fn all_sixteen_pin_masks_literal_rc_order() -> TestResult {
    with_fs(|root| {
        for (mask, slots) in MASK_ORDER.iter().enumerate() {
            let (mut registry, paths) = fixture(root)?;
            for (slot, record) in registry.records.iter_mut().enumerate() {
                record.is_pinned = mask & (1 << slot) != 0;
            }
            let saved = super::super::support::capture(&registry)?;
            TextTabGroups::new(vec![]).reorder_document(&mut registry, 0, 4, None)?;
            layout(&registry, &saved, slots, Some(MASK_ACTIVE[mask]))?;
            disk(&paths)?;
        }
        Ok(())
    })
}

#[test]
fn raw_active_none_valid_invalid_and_same_position_sort() -> TestResult {
    with_fs(|root| {
        for (old, new) in [
            (None, None),
            (Some(0), Some(0)),
            (Some(1), Some(3)),
            (Some(2), Some(1)),
            (Some(3), Some(2)),
            (Some(4), Some(4)),
            (Some(usize::MAX), Some(usize::MAX)),
        ] {
            let (mut registry, paths) = fixture(root)?;
            registry.active = old;
            let saved = super::super::support::capture(&registry)?;
            TextTabGroups::new(vec![]).reorder_document(&mut registry, 1, 4, None)?;
            layout(&registry, &saved, &[0, 2, 3, 1], new)?;
            disk(&paths)?;
        }
        check_pinned_active(root)
    })
}

fn check_pinned_active(root: &Path) -> TestResult {
    for &(from, to, old, new) in PINNED_ACTIVE {
        let (mut registry, paths) = fixture(root)?;
        registry.records[1].is_pinned = true;
        registry.records[3].is_pinned = true;
        registry.active = old;
        let saved = super::super::support::capture(&registry)?;
        TextTabGroups::new(vec![]).reorder_document(&mut registry, from, to, None)?;
        layout(
            &registry,
            &saved,
            if from == 0 {
                &[1, 3, 2, 0]
            } else {
                &[1, 3, 0, 2]
            },
            new,
        )?;
        disk(&paths)?;
    }
    Ok(())
}
