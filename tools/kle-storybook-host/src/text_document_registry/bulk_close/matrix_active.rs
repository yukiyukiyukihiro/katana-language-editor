use super::support::{ACTIVES, Operation, Saved, assert_active_slot};
use super::{TestResult, TextDocumentRegistry};

const FIXTURE_DOCUMENT_COUNT: usize = 4;
const LAST_DOCUMENT_SLOT: usize = 3;

const ALL_NONEMPTY: [Option<usize>; 7] =
    [None, Some(0), Some(0), Some(0), Some(0), Some(0), Some(0)];
const RIGHT_FALLBACK: [Option<usize>; 3] = [Some(0), Some(1), Some(2)];

pub(super) fn check(
    operation: Operation,
    index: usize,
    column: usize,
    before: &[Saved],
    kept: &[usize],
    registry: &TextDocumentRegistry,
) -> TestResult {
    match operation {
        Operation::Other if index < FIXTURE_DOCUMENT_COUNT => {
            assert_active_slot(registry, before, index)?
        }
        Operation::Other => assert_eq!(registry.active, ACTIVES[column]),
        Operation::All => {
            let expected = if kept.is_empty() {
                None
            } else {
                ALL_NONEMPTY[column]
            };
            assert_eq!(registry.active, expected);
        }
        Operation::Right | Operation::Left => {
            assert_directional(operation, index, ACTIVES[column], before, kept, registry)?;
        }
    }
    Ok(())
}

fn assert_directional(
    operation: Operation,
    index: usize,
    old: Option<usize>,
    before: &[Saved],
    kept: &[usize],
    registry: &TextDocumentRegistry,
) -> TestResult {
    match old {
        Some(slot @ 0..=LAST_DOCUMENT_SLOT) if kept.contains(&slot) => {
            assert_active_slot(registry, before, slot)?
        }
        Some(0..=LAST_DOCUMENT_SLOT) => {
            let expected = match operation {
                Operation::Right => *RIGHT_FALLBACK.get(index).ok_or("impossible fallback")?,
                Operation::Left => Some(0),
                _ => return Err("not a directional operation".into()),
            };
            assert_eq!(registry.active, expected);
        }
        _ => assert_eq!(registry.active, old),
    }
    Ok(())
}
