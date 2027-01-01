#[path = "tests/support.rs"]
mod support;

use crate::text_document_registry::tests::{TestResult, with_fs};

#[test]
fn snapshot_copies_raw_metadata_without_changing_open_document_state() -> TestResult {
    with_fs(support::run_filesystem_snapshot_case)
}

#[cfg(unix)]
#[test]
fn snapshot_preserves_non_utf8_raw_path_and_invalid_active_index() -> TestResult {
    with_fs(support::run_non_utf8_snapshot_case)
}
