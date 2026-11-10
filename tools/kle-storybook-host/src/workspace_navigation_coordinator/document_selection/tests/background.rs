use super::super::{DocumentSelectionOutcome, SelectionIntent};
use super::{
    expected,
    snapshot::Snapshot,
    support::{Fixture, TestResult, saved, with_fixture},
};
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use std::{fs, path::PathBuf};

#[test]
fn d09_d11_background_missing_invalid_and_text_are_hostless_without_active() -> TestResult {
    with_fixture(|f| {
        let missing = f.path("missing/deep/file.md");
        let invalid = f.write("invalid.md", &[0xff, 0xfe])?;
        let text = f.write("text.md", b"old body")?;
        for path in [&missing, &invalid, &text] {
            append_hostless(f, path)?;
        }
        assert!(!missing.try_exists()?);
        assert!(!missing.parent().ok_or("parent")?.try_exists()?);
        assert_eq!(fs::read(invalid)?, [0xff, 0xfe]);
        assert_eq!(fs::read(text)?, b"old body");
        Ok(())
    })
}

fn append_hostless(f: &mut Fixture, path: &std::path::Path) -> TestResult {
    let before = Snapshot::capture(f);
    let count = f.nav.open_count();
    let report = f.select(path, SelectionIntent::Background, true);
    assert!(matches!(
        report.outcome,
        DocumentSelectionOutcome::AppendedUnloaded
    ));
    saved(report)?;
    before.slots(f, count + 1)?;
    assert_eq!(f.nav.active_path(), None);
    assert!(f.nav.active_host().is_none());
    assert_eq!(
        f.workspace.expanded_directories,
        [PathBuf::from("x")].into()
    );
    let layout = Records::capture(&f.nav.registry);
    assert!(matches!(&layout.slots[count].payload, Payload::Unloaded));
    assert!(!layout.slots[count].pinned);
    Ok(())
}

#[test]
fn d10_t3_background_existing_and_new_preserve_active_jump_modal_and_full_hosts() -> TestResult {
    with_fixture(|f| {
        let active = f.seed_active()?;
        let target = f.write("later.md", b"later")?;
        let before = Snapshot::capture(f);
        let report = f.select(&target, SelectionIntent::Background, false);
        saved(report)?;
        before.slots(f, 2)?;
        assert_eq!(f.nav.active_path(), Some(active.as_path()));
        assert_eq!(f.nav.scroll_to_line(), Some(37));
        for path in [&target, &active] {
            existing_unchanged(f, path)?;
        }
        expected::all(
            f,
            &[(active.clone(), false), (target, false)],
            Some(0),
            &["x".into()],
        )
    })
}

fn existing_unchanged(f: &mut Fixture, path: &std::path::Path) -> TestResult {
    let full = Snapshot::capture(f);
    let documents = f.documents.clone();
    let report = f.select(path, SelectionIntent::Background, true);
    assert!(matches!(
        report.outcome,
        DocumentSelectionOutcome::BackgroundExisting
    ));
    assert!(report.append_save.is_none());
    assert!(report.unavailable.is_empty());
    full.unchanged(f)?;
    assert_eq!(f.documents, documents);
    Ok(())
}

#[test]
fn d09_background_does_not_classify_or_reject_reference_virtual_or_directory() -> TestResult {
    with_fixture(|f| {
        let directory = f.path("directory");
        fs::create_dir(&directory)?;
        let paths = [
            f.path("missing.PNG"),
            f.path("missing.pdf"),
            PathBuf::from("Katana://unloaded"),
            directory,
        ];
        for path in &paths {
            let report = f.select(path, SelectionIntent::Background, false);
            assert!(matches!(
                report.outcome,
                DocumentSelectionOutcome::AppendedUnloaded
            ));
            saved(report)?;
        }
        let layout = Records::capture(&f.nav.registry);
        assert_eq!(layout.slots.len(), paths.len());
        for (index, path) in paths.iter().enumerate() {
            assert_eq!(layout.slots[index].path.as_os_str(), path.as_os_str());
            assert!(matches!(layout.slots[index].payload, Payload::Unloaded));
        }
        assert_eq!(layout.active, None);
        Ok(())
    })
}
