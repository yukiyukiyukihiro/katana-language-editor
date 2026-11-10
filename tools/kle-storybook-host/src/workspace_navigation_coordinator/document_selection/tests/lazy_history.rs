use super::super::{DocumentSelectionOutcome, SelectionIntent};
use super::{
    host_capture::HostCapture,
    preservation,
    snapshot::Snapshot,
    support::{Fixture, TestResult, saved, with_fixture},
};
use std::{fs, path::Path};

#[test]
fn t6_writable_lazy_repair_keeps_both_rcs_and_edit_history_on_later_selection() -> TestResult {
    with_fixture(|f| {
        let path = f.path("retry.md");
        saved(f.select(&path, SelectionIntent::Background, false))?;
        f.seed_active()?;
        let before = Snapshot::capture(f);
        let documents = f.documents.clone();
        let failed = f.select(&path, SelectionIntent::Foreground, false);
        assert!(matches!(
            failed.outcome,
            DocumentSelectionOutcome::RetainedUnloaded(_error)
        ));
        assert!(failed.append_save.is_none());
        before.slots(f, 2)?;
        fs::write(&path, b"alpha")?;
        let loaded = f.select(&path, SelectionIntent::Foreground, false);
        assert!(matches!(
            loaded.outcome,
            DocumentSelectionOutcome::ReusedText
        ));
        assert!(loaded.append_save.is_none());
        before.slots_except(f, 2, Some(0))?;
        assert_lazy_history(f, &path)?;
        assert_eq!(f.documents, documents);
        Ok(())
    })
}

fn assert_lazy_history(f: &mut Fixture, path: &Path) -> TestResult {
    let host = f.nav.active_host().ok_or("lazy host")?.clone();
    preservation::prepare(&host)?;
    let before = HostCapture::new(&host);
    fs::write(path, b"external disk")?;
    f.nav.scroll_to_line = Some(99);
    let report = f.select(path, SelectionIntent::Foreground, true);
    assert!(matches!(
        report.outcome,
        DocumentSelectionOutcome::ReusedText
    ));
    assert!(report.append_save.is_none());
    assert_eq!(f.nav.scroll_to_line(), Some(99));
    before.unchanged(f.nav.active_host().ok_or("reused lazy host")?)?;
    assert!(!host.state().read_only);
    assert_eq!(fs::read(path)?, b"external disk");
    preservation::roundtrip(&host)?;
    assert_eq!(fs::read(path)?, b"external disk");
    Ok(())
}
