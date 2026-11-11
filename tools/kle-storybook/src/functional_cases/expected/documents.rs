use super::ExpectedDocument as Doc;
use crate::functional_cases::{BOLD, ORIGINAL};

const EDIT_REVISION: u64 = 2;
const REDO_REVISION: u64 = 4;
const INITIAL_CURSOR: (usize, usize) = (22, 22);
const EMPTY_CURRENT_CURSOR: (usize, usize) = (21, 21);
const EMPTY_ALL_CURSOR: (usize, usize) = (20, 20);
const REGEX_CURSOR: (usize, usize) = (20, 20);

impl Doc {
    pub(crate) const INITIAL: Self = Self::new(ORIGINAL, INITIAL_CURSOR, 1, (0, 0), false);
    pub(crate) const SELECTED: Self = Self::new(ORIGINAL, (0, 22), 1, (0, 0), false);
    pub(crate) const BOLDED: Self = Self::new(BOLD, (2, 24), EDIT_REVISION, (1, 0), true);
    pub(crate) const UNDO_BOLD: Self = Self::new(ORIGINAL, (0, 22), 3, (0, 1), true);
    pub(crate) const REDO_BOLD: Self = Self::new(BOLD, (2, 24), REDO_REVISION, (1, 0), true);
    pub(crate) const SAVED: Self = Self::new(BOLD, (2, 24), REDO_REVISION, (1, 0), false);
    pub(crate) const UNDO_SAVED: Self = Self::new(ORIGINAL, (0, 22), 5, (0, 1), true);
    pub(crate) const REDO_SAVED: Self = Self::new(BOLD, (2, 24), 6, (1, 0), true);
    pub(crate) const UNDO_REPLACE: Self = Self::new(ORIGINAL, INITIAL_CURSOR, 3, (0, 1), true);
    pub(crate) const TYPED: Self = Self::new("入力", (6, 6), 2, (1, 0), true);

    pub(crate) const fn empty(all: bool, redo: bool) -> Self {
        let text = if all {
            "日本\n⭐️ / ☆\n"
        } else {
            "日本x\n⭐️ / ☆\n"
        };
        Self::new(
            text,
            if all {
                EMPTY_ALL_CURSOR
            } else {
                EMPTY_CURRENT_CURSOR
            },
            if redo { REDO_REVISION } else { EDIT_REVISION },
            (1, 0),
            true,
        )
    }

    pub(crate) const fn nonempty(regex: bool, redo: bool) -> Self {
        let text = if regex {
            "日xx本xx\n⭐️ / ☆\n"
        } else {
            "日Q本Q\n⭐️ / ☆\n"
        };
        Self::new(
            text,
            if regex { REGEX_CURSOR } else { INITIAL_CURSOR },
            if redo { REDO_REVISION } else { EDIT_REVISION },
            (1, 0),
            true,
        )
    }
}
