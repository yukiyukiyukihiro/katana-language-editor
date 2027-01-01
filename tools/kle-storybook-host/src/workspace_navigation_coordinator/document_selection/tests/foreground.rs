use super::super::{DocumentSelectionError, DocumentSelectionOutcome, SelectionIntent};
use super::{
    expected,
    reference_failures::{lazy_status, new_status},
    snapshot::Snapshot,
    support::{Fixture, TestResult, with_fixture},
};
use crate::text_document_registry::direct_selection::fixture::Records;
use crate::{HostError, StorageError};
use std::{fs, io::ErrorKind, path::Path};

#[test]
fn d14_t2_lazy_failures_select_placeholder_and_clear_jump_before_load() -> TestResult {
    for kind in ["missing", "directory", "invalid"] {
        with_fixture(|f| lazy_failure(f, kind))?;
    }
    Ok(())
}

fn lazy_failure(f: &mut Fixture, kind: &str) -> TestResult {
    let path = bad_path(f, kind)?;
    super::support::saved(f.select(&path, SelectionIntent::Background, false))?;
    f.seed_active()?;
    let before = Snapshot::capture(f);
    let documents = f.documents.clone();
    let report = f.select(&path, SelectionIntent::Foreground, true);
    lazy_status(&report);
    assert!(report.append_save.is_none());
    let DocumentSelectionOutcome::RetainedUnloaded(error) = report.outcome else {
        return Err("not lazy failure".into());
    };
    assert_host_error(error, &path, kind)?;
    before.slots(f, 2)?;
    assert_eq!(f.nav.active_path(), Some(path.as_path()));
    assert!(f.nav.active_host().is_none());
    assert_eq!(f.nav.scroll_to_line(), None);
    assert_eq!(f.documents, documents);
    assert_expanded(f, &path);
    f.nav.scroll_to_line = Some(91);
    let retry = f.select(&path, SelectionIntent::Foreground, false);
    assert!(matches!(
        retry.outcome,
        DocumentSelectionOutcome::RetainedUnloaded(_error)
    ));
    assert_eq!(f.nav.scroll_to_line(), Some(91));
    assert!(retry.append_save.is_none());
    assert_bad_source(&path, kind)
}

#[test]
fn d19_t3_new_failures_preserve_old_active_and_jump_but_expand_ancestors() -> TestResult {
    for kind in ["missing", "directory", "invalid"] {
        with_fixture(|f| new_failure(f, kind))?;
    }
    Ok(())
}

fn new_failure(f: &mut Fixture, kind: &str) -> TestResult {
    let active = f.seed_active()?;
    let path = bad_path(f, kind)?;
    let before = Snapshot::capture(f);
    let documents = f.documents.clone();
    let report = f.select(&path, SelectionIntent::Foreground, false);
    new_status(&report);
    let DocumentSelectionOutcome::ForegroundLoadFailed(error) = report.outcome else {
        return Err("new failure lost".into());
    };
    assert_host_error(error, &path, kind)?;
    assert!(report.append_save.is_none());
    assert_eq!(f.nav.active_path(), Some(active.as_path()));
    assert_eq!(f.nav.scroll_to_line(), Some(37));
    before.slots(f, 1)?;
    assert_eq!(f.documents, documents);
    assert_expanded(f, &path);
    assert_bad_source(&path, kind)
}

fn assert_bad_source(path: &Path, kind: &str) -> TestResult {
    match kind {
        "missing" => assert!(!path.try_exists()?),
        "directory" => assert!(fs::metadata(path)?.is_dir()),
        "invalid" => assert_eq!(fs::read(path)?, [0xff]),
        other => return Err(format!("unknown source case {other}").into()),
    }
    Ok(())
}

pub(super) fn bad_path(f: &Fixture, kind: &str) -> TestResult<std::path::PathBuf> {
    let path = f.path(&format!("deep/{kind}/target.md"));
    match kind {
        "missing" => (),
        "directory" => fs::create_dir_all(&path)?,
        "invalid" => {
            f.write("deep/invalid/target.md", &[0xff])?;
        }
        other => return Err(format!("unknown case {other}").into()),
    }
    Ok(path)
}

fn assert_host_error(error: DocumentSelectionError, requested: &Path, kind: &str) -> TestResult {
    let DocumentSelectionError::Host {
        requested_path,
        source,
    } = error
    else {
        return Err("host error lost".into());
    };
    assert_eq!(requested_path.as_os_str(), requested.as_os_str());
    let HostError::Storage(StorageError::Io { path, source }) = source else {
        return Err("storage source lost".into());
    };
    match kind {
        "missing" => {
            assert_eq!(source.kind(), ErrorKind::NotFound);
            assert_eq!(path, requested);
        }
        "invalid" => assert_eq!(source.kind(), ErrorKind::InvalidData),
        "directory" => assert_ne!(source.kind(), ErrorKind::NotFound),
        other => return Err(format!("unknown error case {other}").into()),
    }
    Ok(())
}

pub(super) fn assert_expanded(f: &Fixture, path: &Path) {
    let expected: std::collections::HashSet<_> = expected::ancestors(path).into_iter().collect();
    assert_eq!(f.workspace.expanded_directories, expected);
    assert!(!f.workspace.expanded_directories.contains(Path::new("")));
}

pub(super) fn background_placeholder(f: &mut Fixture, path: &Path, existed: bool) -> TestResult {
    let before = Snapshot::capture(f);
    let active = Records::capture(&f.nav.registry).active;
    let report = f.select(path, SelectionIntent::Background, true);
    assert!(matches!(
        report.outcome,
        DocumentSelectionOutcome::AppendedUnloaded
    ));
    super::support::saved(report)?;
    before.slots(f, 4)?;
    assert_eq!(Records::capture(&f.nav.registry).active, active);
    assert_eq!(f.nav.scroll_to_line(), Some(37));
    assert_eq!(
        f.workspace.expanded_directories,
        [std::path::PathBuf::from("x")].into()
    );
    let slot = f
        .nav
        .registry
        .first_registered(path)
        .ok_or("background slot")?
        .slot;
    assert_eq!(f.nav.registry.toggle_pin(slot), Some(true));
    if existed {
        fs::remove_file(path)?;
    }
    Ok(())
}

pub(super) fn not_found(error: DocumentSelectionError, requested: &Path) -> TestResult {
    let DocumentSelectionError::Host {
        requested_path,
        source,
    } = error
    else {
        return Err("Host error lost".into());
    };
    assert_eq!(requested_path.as_os_str(), requested.as_os_str());
    let HostError::Storage(StorageError::Io { path, source }) = source else {
        return Err("real IO source lost".into());
    };
    assert_eq!(source.kind(), std::io::ErrorKind::NotFound);
    assert_eq!(path.as_os_str(), requested.as_os_str());
    Ok(())
}

pub(super) fn source_absent(f: &Fixture, path: &Path) -> TestResult {
    assert!(!path.try_exists()?);
    assert_eq!(fs::read(f.path("active.md"))?, b"alpha");
    assert_eq!(fs::read(f.path("readonly.md"))?, b"readonly");
    assert!(!f.path("unrelated.md").try_exists()?);
    Ok(())
}
