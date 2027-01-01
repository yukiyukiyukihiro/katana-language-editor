use super::super::{DocumentSelectionOutcome, SelectionIntent, UnavailableDocumentEffect};
use super::{
    foreground::assert_expanded,
    snapshot::Snapshot,
    support::{Fixture, TestResult, saved, with_fixture},
};
use crate::WorkspaceUnsupportedKind;
use std::path::PathBuf;

#[test]
fn unsupported_reference_new_and_existing_never_report_loaded_parity() -> TestResult {
    for (name, kind) in [
        ("image.png", WorkspaceUnsupportedKind::Image),
        ("document.pdf", WorkspaceUnsupportedKind::BinaryDocument),
    ] {
        with_fixture(|f| unsupported_case(f, name, kind))?;
    }
    Ok(())
}

fn unsupported_case(f: &mut Fixture, name: &str, kind: WorkspaceUnsupportedKind) -> TestResult {
    f.seed_active()?;
    let path = f.write(&format!("deep/{name}"), b"reference bytes")?;
    let before = Snapshot::capture(f);
    let report = f.select(&path, SelectionIntent::Foreground, false);
    let DocumentSelectionOutcome::Unsupported(actual) = report.outcome else {
        return Err("not unsupported".into());
    };
    assert_eq!(actual, kind);
    assert!(report.append_save.is_none());
    before.slots(f, 1)?;
    assert_eq!(f.nav.scroll_to_line(), Some(37));
    assert_expanded(f, &path);
    saved(f.select(&path, SelectionIntent::Background, false))?;
    let report = f.select(&path, SelectionIntent::Foreground, false);
    assert!(
        matches!(report.outcome, DocumentSelectionOutcome::Unsupported(actual) if actual == kind)
    );
    assert_eq!(f.nav.active_path(), Some(path.as_path()));
    assert!(f.nav.active_host().is_none());
    assert!(report.append_save.is_none());
    assert_eq!(f.nav.scroll_to_line(), None);
    Ok(())
}

#[test]
fn virtual_unloaded_is_retained_without_loader_and_new_is_unsupported() -> TestResult {
    with_fixture(|f| {
        let path = PathBuf::from("Katana://direct");
        let report = f.select(&path, SelectionIntent::Foreground, false);
        assert!(matches!(
            report.outcome,
            DocumentSelectionOutcome::Unsupported(WorkspaceUnsupportedKind::VirtualPath)
        ));
        assert!(report.append_save.is_none());
        assert_eq!(f.nav.open_count(), 0);
        saved(f.select(&path, SelectionIntent::Background, false))?;
        f.nav.scroll_to_line = Some(23);
        retain_virtual(f, &path)
    })
}

fn retain_virtual(f: &mut Fixture, path: &std::path::Path) -> TestResult {
    let report = f.select(path, SelectionIntent::Foreground, true);
    assert!(matches!(
        report.outcome,
        DocumentSelectionOutcome::RetainedVirtualUnloaded
    ));
    assert!(report.append_save.is_none());
    assert_eq!(f.nav.active_path(), Some(path));
    assert!(f.nav.active_host().is_none());
    assert_eq!(f.nav.scroll_to_line(), None);
    Ok(())
}

#[test]
fn unavailable_effects_are_explicit_and_never_applied_trace() -> TestResult {
    with_fixture(|f| {
        let path = f.write("text.md", b"text")?;
        let report = f.select(&path, SelectionIntent::Foreground, false);
        assert!(matches!(
            report.outcome,
            DocumentSelectionOutcome::OpenedText
        ));
        assert_eq!(
            report.unavailable,
            vec![
                UnavailableDocumentEffect::Preview,
                UnavailableDocumentEffect::Diagnostics,
                UnavailableDocumentEffect::ScrollToActiveTab,
                UnavailableDocumentEffect::GlobalDocumentSearch,
                UnavailableDocumentEffect::KucLease,
                UnavailableDocumentEffect::SplitInitialization,
                UnavailableDocumentEffect::TocReset,
            ]
        );
        saved(report)?;
        reselect_effects(f, &path)
    })
}

fn reselect_effects(f: &mut Fixture, path: &std::path::Path) -> TestResult {
    let report = f.select(path, SelectionIntent::Foreground, true);
    assert!(
        !report
            .unavailable
            .contains(&UnavailableDocumentEffect::TocReset)
    );
    assert!(
        !report
            .unavailable
            .contains(&UnavailableDocumentEffect::SplitInitialization)
    );
    assert_eq!(report.unavailable.len(), 5);
    assert!(report.append_save.is_none());
    assert!(f.nav.view_modes.is_empty());
    Ok(())
}
