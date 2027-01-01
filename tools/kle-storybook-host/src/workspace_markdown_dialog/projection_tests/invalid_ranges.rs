use super::super::{WorkspaceMarkdownSelectionError, rows};
use super::support::Support;
use crate::WorkspaceContentSearchReport;
use katana_ui_core::egui::text_command_surface::SearchHighlightProjectionError;
use std::path::PathBuf;

const RANGE_INDEX: usize = 0;
const REVERSED_START: usize = 4;
const REVERSED_END: usize = 3;
const OUT_OF_BOUNDS_END: usize = 7;
const SNIPPET_BYTE_LEN: usize = 6;
const INVALID_BOUNDARY_START: usize = 1;
const INVALID_BOUNDARY_END: usize = 3;
const REVISION: u64 = Support::REVISION;

#[test]
fn rejects_invalid_logical_highlights_without_losing_the_typed_cause() {
    assert_rejected_range(
        std::ops::Range {
            start: REVERSED_START,
            end: REVERSED_END,
        },
        SearchHighlightProjectionError::Reversed {
            index: RANGE_INDEX,
            start: REVERSED_START,
            end: REVERSED_END,
        },
    );
    assert_rejected_range(
        RANGE_INDEX..OUT_OF_BOUNDS_END,
        SearchHighlightProjectionError::OutOfBounds {
            index: RANGE_INDEX,
            start: RANGE_INDEX,
            end: OUT_OF_BOUNDS_END,
            len: SNIPPET_BYTE_LEN,
        },
    );
    assert_rejected_range(
        INVALID_BOUNDARY_START..INVALID_BOUNDARY_END,
        SearchHighlightProjectionError::InvalidUtf8Boundary {
            index: RANGE_INDEX,
            start: INVALID_BOUNDARY_START,
            end: INVALID_BOUNDARY_END,
        },
    );
}

fn assert_rejected_range(range: std::ops::Range<usize>, expected: SearchHighlightProjectionError) {
    let report = report_with_range(range.clone());
    let result = rows::project(&report, REVISION, &Support::labels(), None);
    assert!(
        matches!(result, Err(WorkspaceMarkdownSelectionError::Highlight(error)) if error == expected)
    );
    assert_eq!(report.hits[RANGE_INDEX].byte_range, range);
    assert_eq!(report.hits[RANGE_INDEX].snippet, "⭐️");
}

fn report_with_range(range: std::ops::Range<usize>) -> WorkspaceContentSearchReport {
    WorkspaceContentSearchReport {
        hits: vec![crate::WorkspaceContentHit {
            path: PathBuf::from("raw-name.md"),
            line_index: RANGE_INDEX,
            byte_range: range,
            snippet: "⭐️".to_owned(),
        }],
        unreadable: Vec::new(),
    }
}
