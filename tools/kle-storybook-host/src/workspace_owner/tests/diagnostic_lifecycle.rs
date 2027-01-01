use super::{TestResult, fixture::Fixture};
use crate::{SelectionIntent, WorkspaceBulkClose, WorkspaceCloseOutcome};
use std::path::{Path, PathBuf};

#[test]
fn single_close_evicts_only_the_closed_document_from_diagnostics() -> TestResult {
    let (mut fixture, removed, kept) = diagnostic_tabs()?;
    let slot = tab_slot(&fixture, &removed)?;
    let close = fixture.owner.request_close_document(slot)?;
    close.binding_epoch?;
    assert_eq!(
        close.outcome.outcome,
        WorkspaceCloseOutcome::Closed {
            path: Some(removed.clone()),
        }
    );
    close.outcome.persistence.ok_or("close did not persist")??;
    assert!(fixture.owner.diagnostics.for_path(&removed).is_empty());
    assert!(has_cached_md047(&fixture, &kept));
    assert!(!has_visible_md047(&fixture, &removed));
    assert!(has_visible_md047(&fixture, &kept));
    Ok(())
}

#[test]
fn bulk_close_excludes_closed_diagnostics_without_evicting_the_fixed_cache() -> TestResult {
    let (mut fixture, removed, kept) = diagnostic_tabs()?;
    let slot = tab_slot(&fixture, &kept)?;
    let close = fixture
        .owner
        .close_documents_bulk(WorkspaceBulkClose::Others(slot))?;
    close.binding_epoch?;
    assert_eq!(close.outcome.outcome, WorkspaceCloseOutcome::BulkProcessed);
    close
        .outcome
        .persistence
        .ok_or("bulk close did not persist")??;
    assert!(has_cached_md047(&fixture, &removed));
    assert!(!has_visible_md047(&fixture, &removed));
    assert!(has_visible_md047(&fixture, &kept));
    Ok(())
}

fn diagnostic_tabs() -> TestResult<(Fixture, PathBuf, PathBuf)> {
    let mut fixture = Fixture::new(Some(0), false)?;
    let removed = fixture.directory.path().join("closed.md");
    let kept = fixture.directory.path().join("kept.md");
    for path in [&removed, &kept] {
        std::fs::write(path, "# Title\n\nMissing final newline")?;
        let selected = fixture
            .owner
            .select_document(path, SelectionIntent::Background)?;
        selected.binding_epoch?;
    }
    fixture.owner.diagnostic_report()?;
    for path in [&removed, &kept] {
        assert!(has_cached_md047(&fixture, path));
        assert!(has_visible_md047(&fixture, path));
    }
    Ok((fixture, removed, kept))
}

fn tab_slot(fixture: &Fixture, path: &Path) -> TestResult<usize> {
    fixture
        .owner
        .view()
        .documents
        .iter()
        .position(|doc| doc.path == path)
        .ok_or_else(|| "diagnostic document not open".into())
}

fn has_cached_md047(fixture: &Fixture, path: &Path) -> bool {
    fixture
        .owner
        .diagnostics
        .for_path(path)
        .iter()
        .any(|entry| entry.rule_id == "MD047")
}

fn has_visible_md047(fixture: &Fixture, path: &Path) -> bool {
    fixture
        .owner
        .open_tab_diagnostics()
        .any(|entry| entry.file == path && entry.rule_id == "MD047")
}
