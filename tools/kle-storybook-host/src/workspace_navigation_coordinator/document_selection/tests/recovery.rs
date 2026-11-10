use super::super::{DocumentSelectionOutcome, SelectionIntent};
use super::{
    foreground::assert_expanded,
    host_capture::HostCapture,
    support::{TestResult, saved, with_fixture},
};
use crate::text_document_registry::direct_selection::fixture::Records;
use std::fs;

#[test]
fn d12_d13_t6_lazy_failure_repair_selection_time_read_and_loaded_reuse() -> TestResult {
    with_fixture(|f| {
        let path = f.path("deep/retry.md");
        saved(f.select(&path, SelectionIntent::Background, false))?;
        assert_eq!(f.nav.registry.toggle_pin(0), Some(true));
        f.seed_active()?;
        let closed = f.path("closed.md");
        Records::recent(&mut f.nav.registry, &closed, true);
        let documents = f.documents.clone();
        let failed = f.select(&path, SelectionIntent::Foreground, true);
        assert!(matches!(
            failed.outcome,
            DocumentSelectionOutcome::RetainedUnloaded(_error)
        ));
        assert!(failed.append_save.is_none());
        assert_eq!(f.nav.active_path(), Some(path.as_path()));
        assert!(f.nav.active_host().is_none());
        assert_eq!(f.nav.registry.is_pinned(0), Some(true));
        assert_repaired(f, &path)?;
        assert_eq!(f.documents, documents);
        assert_expanded(f, &path);
        Ok(())
    })
}

fn assert_repaired(f: &mut super::support::Fixture, path: &std::path::Path) -> TestResult {
    f.write("deep/retry.md", b"repaired new")?;
    let loaded = f.select(path, SelectionIntent::Foreground, true);
    assert!(matches!(
        loaded.outcome,
        DocumentSelectionOutcome::ReusedText
    ));
    assert!(loaded.append_save.is_none());
    let host = f.nav.active_host().ok_or("lazy host")?.clone();
    assert_eq!(host.state().text, "repaired new");
    assert!(host.state().read_only);
    assert_eq!(f.nav.registry.is_pinned(0), Some(true));
    super::preservation::reject_readonly(&host)?;
    assert_retry_reuses(f, path, &host)
}

fn assert_retry_reuses(
    f: &mut super::support::Fixture,
    path: &std::path::Path,
    host: &crate::FunctionalEditorHost,
) -> TestResult {
    let captured = HostCapture::new(host);
    let recent = Records::capture(&f.nav.registry).recent;
    fs::write(path, b"external change after load")?;
    let report = f.select(path, SelectionIntent::Foreground, false);
    assert!(matches!(
        report.outcome,
        DocumentSelectionOutcome::ReusedText
    ));
    assert!(report.append_save.is_none());
    captured.unchanged(f.nav.active_host().ok_or("reused host")?)?;
    assert_eq!(Records::capture(&f.nav.registry).recent, recent);
    assert_eq!(fs::read(path)?, b"external change after load");
    assert_eq!(f.nav.open_count(), 2);
    Ok(())
}

#[test]
fn d12_background_does_not_cache_text_before_lazy_materialization() -> TestResult {
    with_fixture(|f| {
        let path = f.write("changed.md", b"old")?;
        saved(f.select(&path, SelectionIntent::Background, false))?;
        fs::write(&path, b"new at selection")?;
        let report = f.select(&path, SelectionIntent::Foreground, false);
        assert!(matches!(
            report.outcome,
            DocumentSelectionOutcome::ReusedText
        ));
        assert!(report.append_save.is_none());
        assert_eq!(
            f.nav.active_host().ok_or("host")?.state().text,
            "new at selection"
        );
        assert_eq!(f.nav.open_count(), 1);
        Ok(())
    })
}
