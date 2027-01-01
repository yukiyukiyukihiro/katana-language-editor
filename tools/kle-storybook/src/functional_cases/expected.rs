use super::{InputFailure, StorybookHost};
use kle_storybook_host::{ActiveDocumentView, DocumentState, WorkspaceSearchView};
use std::{fmt::Debug, path::Path};
mod documents;

pub(super) const FIRST_MATCH_RANGE: (usize, usize) = (3, 4);
pub(super) const SECOND_MATCH_RANGE: (usize, usize) = (7, 8);
pub(super) const ORIGINAL_MATCH_RANGES: &[(usize, usize)] =
    &[FIRST_MATCH_RANGE, SECOND_MATCH_RANGE];
pub(super) const EMPTY_REPLACEMENT_MATCH_RANGE: &[(usize, usize)] = &[(6, 7)];
pub(super) const REGEX_DOUBLED_MATCH_RANGES: &[(usize, usize)] = &[(3, 4), (4, 5), (8, 9), (9, 10)];

#[derive(Clone, Copy)]
pub(super) struct ExpectedDocument {
    text: &'static str,
    selection: (usize, usize),
    revision: u64,
    history: (usize, usize),
    dirty: bool,
    read_only: bool,
}

impl ExpectedDocument {
    pub(super) const fn new(
        text: &'static str,
        selection: (usize, usize),
        revision: u64,
        history: (usize, usize),
        dirty: bool,
    ) -> Self {
        Self {
            text,
            selection,
            revision,
            history,
            dirty,
            read_only: false,
        }
    }

    pub(super) fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }

    fn verify(&self, case: &'static str, state: &DocumentState) -> Result<(), InputFailure> {
        equal(case, self.text, state.text.as_str())?;
        equal(
            case,
            self.selection,
            (state.selection.anchor(), state.selection.focus()),
        )?;
        equal(case, self.revision, state.revision)?;
        equal(case, self.history, (state.undo_len, state.redo_len))?;
        equal(case, self.dirty, state.dirty)?;
        equal(case, self.read_only, state.read_only)
    }
}

pub(super) struct ExpectedSearch {
    pub(super) query: &'static str,
    pub(super) replacement: &'static str,
    pub(super) regex: bool,
    pub(super) ranges: Option<&'static [(usize, usize)]>,
    pub(super) active: Option<usize>,
    pub(super) invalid: bool,
}

impl ExpectedSearch {
    pub(super) const fn x(active: Option<usize>) -> Self {
        Self {
            query: "x",
            replacement: "",
            regex: false,
            ranges: Some(ORIGINAL_MATCH_RANGES),
            active,
            invalid: false,
        }
    }

    fn verify(&self, case: &'static str, state: &WorkspaceSearchView) -> Result<(), InputFailure> {
        equal(case, true, state.visible)?;
        equal(case, self.query, state.query.as_str())?;
        equal(case, self.replacement, state.replacement.as_str())?;
        equal(case, self.regex, state.regex)?;
        equal(
            case,
            (false, false),
            (state.case_sensitive, state.whole_word),
        )?;
        let ranges = state.matches.as_ref().map(|items| {
            items
                .iter()
                .map(|range| (range.start, range.end))
                .collect::<Vec<_>>()
        });
        equal(case, self.ranges.map(|items| items.to_vec()), ranges)?;
        equal(case, self.active, state.active_index)?;
        equal(case, self.invalid, state.validation_error.is_some())
    }
}

fn equal<T: PartialEq + Debug>(
    case: &'static str,
    expected: T,
    actual: T,
) -> Result<(), InputFailure> {
    if actual != expected {
        return Err(InputFailure::Effect {
            case,
            expected: format!("{expected:?}"),
            actual: format!("{actual:?}"),
        });
    }
    Ok(())
}

impl StorybookHost {
    pub(super) fn expect_document(
        &self,
        case: &'static str,
        root: &Path,
        expected: ExpectedDocument,
    ) -> Result<(), InputFailure> {
        let owner = self
            .workspace
            .as_ref()
            .ok_or(InputFailure::Observation("real workspace missing"))?
            .owner
            .try_borrow()
            .map_err(|_| InputFailure::Observation("owner borrowed"))?;
        equal(case, Some(root), owner.view().workspace.root.as_deref())?;
        let ActiveDocumentView::Text { path, state } = owner.view().active else {
            return Err(InputFailure::Observation("active text document missing"));
        };
        equal(case, root.join("document.md"), path)?;
        expected.verify(case, &state)
    }

    pub(super) fn expect_search(
        &self,
        case: &'static str,
        expected: ExpectedSearch,
    ) -> Result<(), InputFailure> {
        let observed = self.observe_search()?;
        expected.verify(case, &observed)
    }

    pub(super) fn observe_search(&self) -> Result<WorkspaceSearchView, InputFailure> {
        let owner = self
            .workspace
            .as_ref()
            .ok_or(InputFailure::Observation("real workspace missing"))?
            .owner
            .try_borrow()
            .map_err(|_| InputFailure::Observation("owner borrowed"))?;
        owner
            .view()
            .search
            .map_err(InputFailure::SearchObservation)?
            .ok_or(InputFailure::Observation("search state missing"))
    }

    pub(super) fn expect_scroll_range(&self, start: usize, end: usize) -> Result<(), InputFailure> {
        let actual = self
            .observe_search()?
            .pending_scroll
            .map(|request| request.target);
        equal(
            "search scroll request",
            Some(
                katana_ui_core::text_surface::TextSurfaceScrollTarget::ByteRange {
                    byte_start: start,
                    byte_end: end,
                },
            ),
            actual,
        )
    }
}
