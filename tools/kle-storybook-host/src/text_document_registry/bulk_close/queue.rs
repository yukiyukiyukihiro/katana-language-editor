use super::support::{
    LONG_NAMES, Operation, assert_layout, assert_queue, capture, closed_slots, loaded,
};
use super::{TestResult, TextDocumentRegistry, with_fs};
use crate::FunctionalEditorHost;
use crate::text_document_registry::RecordContent;
use crate::text_document_registry::tests::explicit_text;
use std::{path::Path, path::PathBuf};

const DUPLICATE_SOURCE_SLOT: usize = 5;
const DUPLICATE_TARGET_SLOT: usize = 6;

const SEED: &[(&str, bool)] = &[
    ("old", true),
    ("old", false),
    ("A", true),
    ("B", false),
    ("A", false),
    ("C", true),
    ("B", true),
    ("C", false),
];
const OLD_TAIL: &[(&str, bool)] = &[
    ("A", true),
    ("B", false),
    ("A", false),
    ("C", true),
    ("B", true),
    ("C", false),
];

struct Row {
    operation: Operation,
    count: usize,
    index: usize,
    kept: &'static [usize],
    active: Option<usize>,
    queued: &'static [usize],
}

const BOUNDARIES: &[Row] = &[
    Row {
        operation: Operation::Other,
        count: 5,
        index: 0,
        kept: &[0],
        active: Some(0),
        queued: &[1, 2, 3, 4],
    },
    Row {
        operation: Operation::All,
        count: 4,
        index: 0,
        kept: &[],
        active: None,
        queued: &[0, 1, 2, 3],
    },
    Row {
        operation: Operation::Right,
        count: 5,
        index: 0,
        kept: &[0],
        active: Some(0),
        queued: &[1, 2, 3, 4],
    },
    Row {
        operation: Operation::Left,
        count: 5,
        index: 4,
        kept: &[4],
        active: Some(0),
        queued: &[0, 1, 2, 3],
    },
];
const E_TO_N: &[usize] = &[4, 5, 6, 7, 8, 9, 10, 11, 12, 13];
const D_TO_M: &[usize] = &[3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
const LONG: &[Row] = &[
    Row {
        operation: Operation::Other,
        count: 14,
        index: 0,
        kept: &[0],
        active: Some(0),
        queued: E_TO_N,
    },
    Row {
        operation: Operation::All,
        count: 14,
        index: 0,
        kept: &[],
        active: None,
        queued: E_TO_N,
    },
    Row {
        operation: Operation::Right,
        count: 14,
        index: 0,
        kept: &[0],
        active: Some(0),
        queued: E_TO_N,
    },
    Row {
        operation: Operation::Left,
        count: 14,
        index: 13,
        kept: &[13],
        active: Some(0),
        queued: D_TO_M,
    },
];

#[test]
fn eight_old_plus_four_closed_keep_literal_duplicates_pins_and_pop_order() -> TestResult {
    with_fs(|root| {
        for row in BOUNDARIES {
            assert_case(root, row, OLD_TAIL, false)?;
        }
        Ok(())
    })
}

#[test]
fn each_bulk_closes_over_eleven_and_keeps_latest_ten_with_new_duplicates() -> TestResult {
    with_fs(|root| {
        for row in LONG {
            assert_case(root, row, &[], true)?;
        }
        Ok(())
    })
}

fn assert_case(root: &Path, row: &Row, tail: &[(&str, bool)], duplicate: bool) -> TestResult {
    let mut registry = loaded(root, &LONG_NAMES[..row.count], &[])?;
    if duplicate {
        add_duplicate(&mut registry)?;
    }
    for (name, pin) in SEED {
        registry.push_recently_closed(root.join(name), *pin);
    }
    assert_queue(&registry, &paths(root, SEED));
    let before = capture(&registry)?;
    row.operation.apply(&mut registry, row.index);
    assert_layout(&registry, &before, row.kept, row.active)?;
    let mut expected = paths(root, tail);
    expected.extend(closed_slots(&before, row.queued));
    assert_eq!(expected.len(), 10);
    assert_queue(&registry, &expected);
    drain(&mut registry, &expected)?;
    assert_layout(&registry, &before, row.kept, row.active)?;
    Ok(())
}

fn add_duplicate(registry: &mut TextDocumentRegistry) -> TestResult {
    let path = registry.records[DUPLICATE_SOURCE_SLOT].raw_path.clone();
    let host = FunctionalEditorHost::with_file(&path, false)?;
    registry.records[DUPLICATE_TARGET_SLOT].set_content(RecordContent::Text(host));
    registry.records[DUPLICATE_TARGET_SLOT].raw_path = path;
    assert_eq!(
        registry.records[DUPLICATE_SOURCE_SLOT].raw_path,
        registry.records[DUPLICATE_TARGET_SLOT].raw_path
    );
    assert!(!super::same_host(
        explicit_text(&registry.records[DUPLICATE_SOURCE_SLOT])?,
        explicit_text(&registry.records[DUPLICATE_TARGET_SLOT])?
    ));
    Ok(())
}

fn paths(root: &Path, entries: &[(&str, bool)]) -> Vec<(PathBuf, bool)> {
    entries
        .iter()
        .map(|(name, pin)| (root.join(name), *pin))
        .collect()
}

fn drain(registry: &mut TextDocumentRegistry, expected: &[(PathBuf, bool)]) -> TestResult {
    for (offset, (path, pin)) in expected.iter().rev().enumerate() {
        let (actual, actual_pin) = registry.pop_recently_closed().ok_or("queue ended early")?;
        assert_eq!(actual.as_os_str(), path.as_os_str());
        assert_eq!(actual_pin, *pin);
        assert_eq!(registry.recently_closed().count(), 9 - offset);
    }
    assert_eq!(registry.pop_recently_closed(), None);
    assert_queue(registry, &[]);
    Ok(())
}
