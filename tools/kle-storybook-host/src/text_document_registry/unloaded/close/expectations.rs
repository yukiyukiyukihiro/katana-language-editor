use super::{
    LAST_FIXTURE_DOCUMENT_SLOT, Operation, PINNED_DOCUMENT_SLOT, PRIMARY_DOCUMENT_SLOT,
    REMOVED_ACTIVE_DOCUMENT_INDEX, SECOND_DOCUMENT_SLOT,
};

pub(super) fn force_active(active: Option<usize>, closed: usize) -> usize {
    match active {
        None | Some(PRIMARY_DOCUMENT_SLOT) => PRIMARY_DOCUMENT_SLOT,
        Some(SECOND_DOCUMENT_SLOT) if closed == SECOND_DOCUMENT_SLOT => PRIMARY_DOCUMENT_SLOT,
        Some(PINNED_DOCUMENT_SLOT) if closed == PINNED_DOCUMENT_SLOT => {
            REMOVED_ACTIVE_DOCUMENT_INDEX
        }
        Some(index) => index.min(PINNED_DOCUMENT_SLOT),
    }
}

pub(super) fn bulk_layout(operation: Operation) -> (Vec<usize>, Vec<usize>, Vec<bool>) {
    match operation {
        Operation::All => (
            vec![PINNED_DOCUMENT_SLOT],
            vec![0, 1, 2, LAST_FIXTURE_DOCUMENT_SLOT],
            vec![true],
        ),
        Operation::Other => (
            vec![0, PINNED_DOCUMENT_SLOT],
            vec![1, 2, LAST_FIXTURE_DOCUMENT_SLOT],
            vec![false, true],
        ),
        Operation::Right => (
            vec![0, 1, PINNED_DOCUMENT_SLOT],
            vec![2, LAST_FIXTURE_DOCUMENT_SLOT],
            vec![false, false, true],
        ),
        Operation::Left => (
            vec![1, 2, PINNED_DOCUMENT_SLOT, LAST_FIXTURE_DOCUMENT_SLOT],
            vec![0],
            vec![false, false, true, false],
        ),
    }
}

pub(super) fn group_active(active: Option<usize>) -> Option<usize> {
    match active {
        Some(SECOND_DOCUMENT_SLOT) => Some(PRIMARY_DOCUMENT_SLOT),
        Some(PINNED_DOCUMENT_SLOT) => Some(SECOND_DOCUMENT_SLOT),
        None | Some(PRIMARY_DOCUMENT_SLOT) => Some(2),
        Some(index) => Some(index),
    }
}
