#![cfg(test)]

use super::{CaseFixture, TestResult};
use crate::functional_cases::{ExpectedDocument, ORIGINAL};
use crate::host_types_runtime::host_workspace::diagnostics::{DiagnosticRecord, Disposition};
use kle_storybook_host::{HostError, StorageError, WorkspaceEffectOutcome};

#[test]
fn real_context_save_io_failure_preserves_edited_buffer_history_and_disk() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.check_bold_history(&fixture.root)?;
    let path = fixture.root.join("document.md");
    let original_permissions = std::fs::metadata(&path)?.permissions();
    let mut read_only = original_permissions.clone();
    read_only.set_readonly(true);
    std::fs::set_permissions(&path, read_only)?;
    let save = fixture.host.input_save();
    std::fs::set_permissions(&path, original_permissions)?;
    save?;
    assert_storage_failure(&fixture)?;
    fixture.host.expect_document(
        "failed Save preserves edited buffer and history",
        &fixture.root,
        ExpectedDocument::REDO_BOLD,
    )?;
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    fixture.assert_owner()
}

fn assert_storage_failure(fixture: &CaseFixture) -> TestResult {
    fixture.host.diagnostics.ensure_active()?;
    let sample = fixture
        .host
        .diagnostics
        .latest_failure()
        .ok_or("missing Save failure")?;
    assert_eq!(sample.disposition, Disposition::KnownFailure);
    assert!(matches!(&sample.record, DiagnosticRecord::Effect {
        outcome: WorkspaceEffectOutcome::OperationRejected(HostError::Storage(
            StorageError::Io { path, source }
        )), ..
    } if path == &fixture.root.join("document.md")
        && source.kind() == std::io::ErrorKind::PermissionDenied));
    Ok(())
}
