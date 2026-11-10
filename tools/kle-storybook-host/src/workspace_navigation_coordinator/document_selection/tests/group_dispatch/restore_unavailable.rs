use super::{DocumentSelectionOutcome, TestResult, expected, helpers, stages, with_fixture};
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use crate::{SaveStage, WorkspaceUnsupportedKind};
use std::{fs, path::PathBuf};

#[test]
fn direct_restore_retained_image_binary_virtual_applies_saved_pin_not_success() -> TestResult {
    for pin in [false, true] {
        for (name, kind) in [
            ("image.png", WorkspaceUnsupportedKind::Image),
            ("binary.pdf", WorkspaceUnsupportedKind::BinaryDocument),
            ("Katana://restore", WorkspaceUnsupportedKind::VirtualPath),
        ] {
            with_fixture(|f| retained(f, name, kind, pin))?;
        }
    }
    Ok(())
}

fn retained(
    f: &mut super::BFixture,
    name: &str,
    kind: WorkspaceUnsupportedKind,
    pin: bool,
) -> TestResult {
    let old = f.seed_active()?;
    let path = if kind == WorkspaceUnsupportedKind::VirtualPath {
        PathBuf::from(name)
    } else {
        f.write(name, &[255])?
    };
    Records::push(&mut f.nav.registry, &path, !pin, Payload::Unloaded);
    Records::recent(&mut f.nav.registry, &path, pin);
    let report = f.c_restore(false).ok_or("restore")?;
    retained_outcome(&report.selection.outcome, kind);
    super::status::markers(&report.selection, true);
    if kind != WorkspaceUnsupportedKind::VirtualPath {
        assert_eq!(fs::read(&path)?, [255]);
    }
    assert!(report.selection.append_save.is_none());
    assert!(!report.selection.unavailable.is_empty());
    stages::success(&report.final_save?);
    assert!(f.nav.active_host().is_none());
    let active = if pin { 0 } else { 1 };
    assert_eq!(Records::capture(&f.nav.registry).active, Some(active));
    assert_eq!(f.nav.registry.is_pinned(active), Some(pin));
    unavailable_json(f, old, path, kind, pin)
}

fn retained_outcome(outcome: &DocumentSelectionOutcome, kind: WorkspaceUnsupportedKind) {
    if kind == WorkspaceUnsupportedKind::VirtualPath {
        assert!(matches!(
            outcome,
            DocumentSelectionOutcome::RetainedVirtualUnloaded
        ));
    } else {
        assert!(
            matches!(outcome, DocumentSelectionOutcome::Unsupported(actual) if *actual == kind)
        );
    }
}

fn unavailable_json(
    f: &super::BFixture,
    old: PathBuf,
    path: PathBuf,
    kind: WorkspaceUnsupportedKind,
    pin: bool,
) -> TestResult {
    if kind != WorkspaceUnsupportedKind::VirtualPath {
        let tabs = if pin {
            vec![(path.clone(), true), (old, false)]
        } else {
            vec![(old, false), (path.clone(), false)]
        };
        return helpers::all(
            f,
            &tabs,
            Some(if pin { 0 } else { 1 }),
            &expected::ancestors(&path),
        );
    }
    let settings = expected::settings(std::slice::from_ref(&old), Some(if pin { 0 } else { 1 }));
    assert_eq!(f.documents.settings(), settings);
    assert_eq!(super::read(&f.path("settings/settings.json"))?, settings);
    expected::assert_session(
        f,
        expected::session(&[(old, false)], Some(&path), &expected::ancestors(&path)),
    )
}

#[test]
fn direct_restore_new_append_save_failure_does_not_skip_saved_pin_sort_or_final_save() -> TestResult
{
    with_fixture(|f| {
        let old = f.seed_active()?;
        let blocked = f.path("settings/settings.json");
        fs::remove_file(&blocked)?;
        fs::create_dir(&blocked)?;
        let path = f.write("new.md", b"new")?;
        Records::recent(&mut f.nav.registry, &path, true);
        let report = f.c_restore(false).ok_or("restore")?;
        assert!(matches!(
            report.selection.outcome,
            DocumentSelectionOutcome::OpenedText
        ));
        failed_saves(
            report.selection.append_save.ok_or("append SAVE")??,
            report.final_save?,
            &blocked,
        )?;
        assert_eq!(f.nav.active_path(), Some(path.as_path()));
        assert_eq!(f.nav.registry.is_pinned(0), Some(true));
        pinned_session(f, old, &path)?;
        assert!(f.error.is_some());
        assert!(Records::capture(&f.nav.registry).recent.is_empty());
        Ok(())
    })
}

fn pinned_session(f: &super::BFixture, old: PathBuf, path: &std::path::Path) -> TestResult {
    expected::assert_session(
        f,
        expected::session(
            &[(path.to_owned(), true), (old, false)],
            Some(path),
            &expected::ancestors(path),
        ),
    )
}

fn failed_saves(
    append: crate::WorkspaceSaveReport,
    final_save: crate::WorkspaceSaveReport,
    path: &std::path::Path,
) -> TestResult {
    stages::failed(&append, SaveStage::SettingsWrite, path)?;
    stages::failed(&final_save, SaveStage::SettingsWrite, path)
}
