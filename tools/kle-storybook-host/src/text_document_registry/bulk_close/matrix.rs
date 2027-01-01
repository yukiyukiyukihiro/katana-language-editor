use super::super::checkpoint::Checkpoint;
use super::matrix_active;
use super::support::{
    ACTIVES, NAMES, Operation, assert_queue, assert_records, capture, closed_slots, loaded,
    mask_slots, set_pins,
};
use super::{TestResult, TextDocumentRegistry, with_fs};
use std::{path::Path, path::PathBuf};

const PIN_MASK_VARIANTS: u8 = 16;
const FIXTURE_DOCUMENT_COUNT: usize = 4;
const ALL_DOCUMENTS_MASK: u8 = 15;

const INDICES: [usize; 6] = [0, 1, 2, 3, 4, usize::MAX];
const INDEXED: [(Operation, [u8; 6]); 3] = [
    (Operation::Other, [1, 2, 4, 8, 15, 15]),
    (Operation::Right, [1, 3, 7, 15, 15, 15]),
    (Operation::Left, [15, 14, 12, 8, 0, 0]),
];

#[test]
fn indexed_bitset_oracle_defines_all_2016_inputs() -> TestResult {
    with_fs(|root| {
        let mut cases = 0;
        for (operation, row) in INDEXED {
            for (index, base) in INDICES.into_iter().zip(row) {
                cases += run_pins(root, operation, index, base)?;
            }
        }
        assert_eq!(cases, 2016);
        Ok(())
    })
}

#[test]
fn all_bitset_oracle_defines_112_inputs_without_repeated_index() -> TestResult {
    with_fs(|root| {
        assert_eq!(run_pins(root, Operation::All, 0, 0)?, 112);
        Ok(())
    })
}

fn run_pins(root: &Path, operation: Operation, index: usize, base: u8) -> TestResult<usize> {
    let mut cases = 0;
    for pins in 0..PIN_MASK_VARIANTS {
        for column in 0..ACTIVES.len() {
            assert_case(root, operation, index, base | pins, pins, column)?;
            cases += 1;
        }
    }
    Ok(cases)
}

fn assert_case(
    root: &Path,
    operation: Operation,
    index: usize,
    retained_mask: u8,
    pins: u8,
    column: usize,
) -> TestResult {
    let mut registry = loaded(root, NAMES, &[])?;
    prepare(&mut registry, root, pins, ACTIVES[column]);
    let before = capture(&registry)?;
    let no_op = matches!(operation, Operation::Other) && index >= FIXTURE_DOCUMENT_COUNT;
    let checkpoint = Checkpoint::capture(&registry)?;
    operation.apply(&mut registry, index);
    let kept = mask_slots(retained_mask);
    matrix_active::check(operation, index, column, &before, &kept, &registry)?;
    assert_records(&registry, &before, &kept)?;
    let mut queue = seed(root);
    queue.extend(closed_slots(
        &before,
        &mask_slots(ALL_DOCUMENTS_MASK ^ retained_mask),
    ));
    assert_queue(&registry, &queue);
    if no_op {
        checkpoint.assert_unchanged(&registry)?;
    }
    Ok(())
}

fn prepare(registry: &mut TextDocumentRegistry, root: &Path, pins: u8, active: Option<usize>) {
    set_pins(registry, pins);
    registry.active = active;
    registry.recently_closed = seed(root).into();
    assert_eq!(registry.active, active);
    assert_eq!(registry.open_count(), FIXTURE_DOCUMENT_COUNT);
    for (slot, (record, name)) in registry.records.iter().zip(NAMES).enumerate() {
        assert_eq!(record.raw_path.as_os_str(), root.join(name).as_os_str());
        assert_eq!(record.is_pinned, pins & (1 << slot) != 0);
    }
    assert_queue(registry, &seed(root));
}

fn seed(root: &Path) -> Vec<(PathBuf, bool)> {
    vec![(root.join("old"), true), (root.join("old"), false)]
}
