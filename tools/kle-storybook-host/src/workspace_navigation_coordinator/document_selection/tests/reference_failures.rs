use super::super::{
    DocumentSelectionOutcome, DocumentSelectionReport, SelectionIntent, UnavailableDocumentEffect,
};
use super::{
    foreground::{assert_expanded, background_placeholder, not_found, source_absent},
    preservation,
    snapshot::Snapshot,
    support::{Fixture, TestResult, with_fixture},
};
use crate::WorkspaceViewMode;
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[test]
fn missing_reference_new_foreground_keeps_old_state_and_reports_not_found() -> TestResult {
    for name in ["missing.pdf", "missing.PNG"] {
        for existed in [false, true] {
            with_fixture(|f| new_case(f, name, existed))?;
        }
    }
    Ok(())
}

#[test]
fn missing_reference_background_then_foreground_retains_unloaded_and_reports_not_found()
-> TestResult {
    for name in ["missing.pdf", "missing.PNG"] {
        for existed in [false, true] {
            with_fixture(|f| lazy_case(f, name, existed))?;
        }
    }
    Ok(())
}

fn new_case(f: &mut Fixture, name: &str, existed: bool) -> TestResult {
    setup(f)?;
    let (stored, requested) = paths(f, name, existed)?;
    if existed {
        fs::remove_file(&stored)?;
    }
    let before = Snapshot::capture(f);
    let active = Records::capture(&f.nav.registry).active;
    let documents = f.documents.clone();
    let error = f.error.clone();
    let files = workspace_bytes(f)?;
    let report = f.select(&requested, SelectionIntent::Foreground, false);
    new_status(&report);
    assert!(report.append_save.is_none());
    let DocumentSelectionOutcome::ForegroundLoadFailed(source) = report.outcome else {
        return Err("new IO failure lost".into());
    };
    not_found(source, &requested)?;
    before.slots(f, 3)?;
    assert_eq!(Records::capture(&f.nav.registry).active, active);
    assert_eq!(f.nav.active_path(), Some(f.path("readonly.md").as_path()));
    assert_eq!(f.nav.scroll_to_line(), Some(37));
    assert_eq!(f.documents, documents);
    assert_eq!(f.error, error);
    assert_eq!(workspace_bytes(f)?, files);
    assert_expanded(f, &requested);
    source_absent(f, &stored)
}

fn lazy_case(f: &mut Fixture, name: &str, existed: bool) -> TestResult {
    setup(f)?;
    let (stored, requested) = paths(f, name, existed)?;
    background_placeholder(f, &stored, existed)?;
    let before = Snapshot::capture(f);
    let slot = f
        .nav
        .registry
        .first_registered(&requested)
        .ok_or("FIRST slot")?
        .slot;
    let documents = f.documents.clone();
    let error = f.error.clone();
    let files = workspace_bytes(f)?;
    select_lazy(f, &requested)?;
    before.slots(f, 4)?;
    assert_eq!(Records::capture(&f.nav.registry).active, Some(slot));
    assert_eq!(
        f.nav.active_path().ok_or("active path")?.as_os_str(),
        stored.as_os_str()
    );
    assert!(f.nav.active_host().is_none());
    assert_eq!(f.nav.scroll_to_line(), None);
    assert_eq!(f.documents, documents);
    assert_eq!(f.error, error);
    assert_eq!(workspace_bytes(f)?, files);
    assert_expanded(f, &requested);
    source_absent(f, &stored)
}

fn setup(f: &mut Fixture) -> TestResult {
    f.seed_active()?;
    preservation::prepare(f.nav.active_host().ok_or("dirty host")?)?;
    let readonly = f.write("readonly.md", b"readonly")?;
    f.nav.select_filename(&readonly, true)?;
    preservation::reject_readonly(f.nav.active_host().ok_or("readonly host")?)?;
    f.nav.set_active_view_mode(WorkspaceViewMode::Split);
    f.nav.set_search_modal_open(true);
    f.nav.scroll_to_line = Some(37);
    let other = f.path("unrelated.md");
    Records::push(&mut f.nav.registry, &other, true, Payload::Unloaded);
    let recent = f.root.join(".").join("closed.md");
    Records::recent(&mut f.nav.registry, &recent, true);
    Records::recent(&mut f.nav.registry, &recent, false);
    Ok(())
}

fn paths(f: &Fixture, name: &str, existed: bool) -> TestResult<(PathBuf, PathBuf)> {
    fs::create_dir_all(f.path("reference"))?;
    let stored = f.path(&format!("reference/{name}"));
    let requested = f.path("reference").join(".").join(name);
    assert_eq!(stored, requested);
    assert_ne!(stored.as_os_str(), requested.as_os_str());
    if existed {
        fs::write(&stored, b"reference bytes before deletion")?;
    }
    Ok((stored, requested))
}

fn select_lazy(f: &mut Fixture, path: &Path) -> TestResult {
    let report = f.select(path, SelectionIntent::Foreground, false);
    lazy_status(&report);
    assert!(report.append_save.is_none());
    let DocumentSelectionOutcome::RetainedUnloaded(source) = report.outcome else {
        return Err("lazy IO failure lost".into());
    };
    not_found(source, path)
}

fn workspace_bytes(f: &Fixture) -> TestResult<Vec<Option<Vec<u8>>>> {
    let paths = [
        f.path("settings/settings.json"),
        f.path("global/workspace.json"),
        f.session_path()?,
    ];
    let mut bytes = Vec::new();
    for path in paths {
        match fs::read(path) {
            Ok(value) => bytes.push(Some(value)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => bytes.push(None),
            Err(error) => return Err(error.into()),
        }
    }
    Ok(bytes)
}

pub(super) fn new_status(report: &DocumentSelectionReport) {
    assert_eq!(
        report.unavailable,
        vec![UnavailableDocumentEffect::CannotOpenStatus]
    );
}

pub(super) fn lazy_status(report: &DocumentSelectionReport) {
    assert!(
        !report
            .unavailable
            .contains(&UnavailableDocumentEffect::CannotOpenStatus)
    );
}
