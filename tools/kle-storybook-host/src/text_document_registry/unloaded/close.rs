use super::{Capture, Fixture, Path, TestResult, TextTabGroups, group, with_fs};

mod expectations;

pub(super) const FIXTURE_DOCUMENT_COUNT: usize = 5;
const LAST_FIXTURE_DOCUMENT_SLOT: usize = 4;
const PRIMARY_DOCUMENT_SLOT: usize = 0;
const SECOND_DOCUMENT_SLOT: usize = 1;
const PINNED_DOCUMENT_SLOT: usize = 3;
const REMOVED_ACTIVE_DOCUMENT_INDEX: usize = 2;
const REMAINING_DOCUMENT_COUNT: usize = 3;
const FOUR_DOCUMENT_PIN_LAYOUT: usize = 4;
const RIGHT_CLOSE_ANCHOR_SLOT: usize = 1;
const LEFT_CLOSE_ANCHOR_SLOT: usize = 1;

#[test]
fn mixed_force_close_keeps_literal_active_table_and_closed_placeholder_metadata() -> TestResult {
    with_fs(|root| {
        for active in [None, Some(0), Some(1), Some(3), Some(usize::MAX)] {
            for closed in 0..FIXTURE_DOCUMENT_COUNT {
                force(root, active, closed)?;
            }
        }
        Ok(())
    })
}

fn force(root: &Path, active: Option<usize>, closed: usize) -> TestResult {
    let mut fixture = Fixture::new(root, active)?;
    fixture.registry.records[closed].is_pinned = true;
    let before = Capture::new(&fixture.registry);
    let mut recent = fixture.registry.recently_closed.clone();
    recent.push_back((fixture.paths[closed].clone(), true));
    let slots = (0..FIXTURE_DOCUMENT_COUNT)
        .filter(|slot| *slot != closed)
        .collect::<Vec<_>>();
    let adjusted = expectations::force_active(active, closed);
    assert_eq!(
        fixture.registry.force_close(closed),
        Some(fixture.paths[closed].clone())
    );
    before.layout(
        &fixture.registry,
        &slots,
        &[false; FOUR_DOCUMENT_PIN_LAYOUT],
        Some(adjusted),
    )?;
    before.recent(&fixture.registry, &recent.into_iter().collect::<Vec<_>>());
    fixture.assert_disk()?;
    fixture.assert_external()
}

#[test]
fn mixed_bulk_close_all_other_right_left_preserve_pin_payloads_and_literal_active() -> TestResult {
    with_fs(|root| {
        for active in [None, Some(0), Some(1), Some(3), Some(usize::MAX)] {
            for operation in [
                Operation::All,
                Operation::Other,
                Operation::Right,
                Operation::Left,
            ] {
                bulk(root, active, operation)?;
            }
        }
        Ok(())
    })
}

#[derive(Clone, Copy)]
enum Operation {
    All,
    Other,
    Right,
    Left,
}

fn bulk(root: &Path, active: Option<usize>, operation: Operation) -> TestResult {
    let mut fixture = Fixture::new(root, active)?;
    fixture.registry.records[PINNED_DOCUMENT_SLOT].is_pinned = true;
    let before = Capture::new(&fixture.registry);
    let mut recent = fixture.registry.recently_closed.clone();
    let (slots, closed, pins) = expectations::bulk_layout(operation);
    for index in closed {
        recent.push_back((fixture.paths[index].clone(), false));
    }
    let expected = active_after(operation, active);
    match operation {
        Operation::All => fixture.registry.close_all_text(),
        Operation::Other => fixture.registry.close_other_text(0),
        Operation::Right => fixture.registry.close_right_text(RIGHT_CLOSE_ANCHOR_SLOT),
        Operation::Left => fixture.registry.close_left_text(LEFT_CLOSE_ANCHOR_SLOT),
    }
    before.layout(&fixture.registry, &slots, &pins, expected)?;
    before.recent(&fixture.registry, &recent.into_iter().collect::<Vec<_>>());
    fixture.assert_disk()?;
    fixture.assert_external()
}

fn active_after(operation: Operation, active: Option<usize>) -> Option<usize> {
    match operation {
        Operation::All => {
            if active.is_some() {
                Some(0)
            } else {
                None
            }
        }
        Operation::Other => Some(0),
        Operation::Right => match active {
            None => None,
            Some(PRIMARY_DOCUMENT_SLOT) => Some(PRIMARY_DOCUMENT_SLOT),
            Some(1) => Some(1),
            Some(PINNED_DOCUMENT_SLOT) => Some(REMOVED_ACTIVE_DOCUMENT_INDEX),
            Some(index) => Some(index),
        },
        Operation::Left => match active {
            None => None,
            Some(PRIMARY_DOCUMENT_SLOT) | Some(SECOND_DOCUMENT_SLOT) => Some(PRIMARY_DOCUMENT_SLOT),
            Some(PINNED_DOCUMENT_SLOT) => Some(REMOVED_ACTIVE_DOCUMENT_INDEX),
            Some(index) => Some(index),
        },
    }
}

#[test]
fn mixed_group_close_queues_placeholder_pins_and_keeps_external_closed_host_history() -> TestResult
{
    with_fs(|root| {
        for active in [None, Some(0), Some(1), Some(3)] {
            group_close(root, active)?;
        }
        Ok(())
    })
}

fn group_close(root: &Path, active: Option<usize>) -> TestResult {
    let mut fixture = Fixture::new(root, active)?;
    fixture.registry.records[REMOVED_ACTIVE_DOCUMENT_INDEX].is_pinned = true;
    let before = Capture::new(&fixture.registry);
    let mut recent = fixture.registry.recently_closed.clone();
    recent.extend([
        (fixture.paths[PRIMARY_DOCUMENT_SLOT].clone(), false),
        (fixture.paths[REMOVED_ACTIVE_DOCUMENT_INDEX].clone(), true),
    ]);
    let mut groups = TextTabGroups::new(vec![group(
        "g",
        &[
            fixture.paths[PRIMARY_DOCUMENT_SLOT].clone(),
            fixture.paths[REMOVED_ACTIVE_DOCUMENT_INDEX].clone(),
        ],
    )]);
    groups.close_group("g", &mut fixture.registry);
    let expected = expectations::group_active(active);
    before.layout(
        &fixture.registry,
        &[1, PINNED_DOCUMENT_SLOT, LAST_FIXTURE_DOCUMENT_SLOT],
        &[false; REMAINING_DOCUMENT_COUNT],
        expected,
    )?;
    before.recent(&fixture.registry, &recent.into_iter().collect::<Vec<_>>());
    assert!(groups.groups().is_empty());
    fixture.assert_disk()?;
    fixture.assert_external()?;
    Ok(())
}
