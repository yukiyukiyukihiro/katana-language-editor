use super::{
    BFixture, DocumentSelectionOutcome, TestResult, expected, helpers, initial_groups_plus, saved,
    stages, undelivered, with_fixture,
};
use crate::{DocumentSelectionError, WorkspaceUnsupportedKind};
use std::{fs, path::Path};

#[test]
fn i5_first_io_failures_keep_active_and_enqueue_duplicate_rest() -> TestResult {
    for name in [
        "missing.md",
        "directory.md",
        "invalid.md",
        "missing.pdf",
        "missing.png",
    ] {
        with_fixture(|f| io_failure(f, name))?;
    }
    Ok(())
}

fn io_failure(f: &mut BFixture, name: &str) -> TestResult {
    let old = f.seed_active()?;
    fs::create_dir(f.path("directory.md"))?;
    let invalid = f.write("invalid.md", &[255, 254])?;
    let bad = f.path(name);
    let tail = f.path("tail.md");
    let paths = vec![bad.clone(), bad.clone(), tail.clone()];
    let report = f.i5_create("io", "", paths.clone(), true);
    undelivered(&report);
    stages::success(&report.dispatch.save_before_open?);
    let first = report.dispatch.first.ok_or("first")?;
    check_io(&first, &bad)?;
    assert_eq!(helpers::pending(f), [bad.clone(), tail]);
    assert_eq!(f.nav.active_path(), Some(old.as_path()));
    assert_eq!(f.nav.scroll_to_line(), Some(37));
    assert_eq!(fs::read(invalid)?, [255, 254]);
    helpers::with_groups(
        f,
        &[(old, false)],
        Some(0),
        initial_groups_plus(&report.group_id, "io", "", &paths),
    )?;
    check_queued_duplicate(f, bad)
}

fn check_queued_duplicate(f: &mut BFixture, bad: std::path::PathBuf) -> TestResult {
    let poll = f.c_poll(false);
    assert_eq!(poll.popped, Some(bad));
    assert!(poll.repaint_required);
    assert!(matches!(
        poll.selection.ok_or("poll")?.outcome,
        DocumentSelectionOutcome::AppendedUnloaded
    ));
    Ok(())
}

fn check_io(first: &crate::DocumentSelectionReport, bad: &Path) -> TestResult {
    super::super::status::markers(first, false);
    assert!(first.append_save.is_none());
    let DocumentSelectionOutcome::ForegroundLoadFailed(DocumentSelectionError::Host {
        requested_path,
        source,
    }) = &first.outcome
    else {
        return Err("typed Host failure required".into());
    };
    assert_eq!(requested_path.as_os_str(), bad.as_os_str());
    assert!(matches!(source, crate::HostError::Storage(_error)));
    Ok(())
}

#[test]
fn i5_reference_unsupported_first_keeps_queue_and_real_b_outcome() -> TestResult {
    for (name, kind) in [
        ("image.png", WorkspaceUnsupportedKind::Image),
        ("binary.pdf", WorkspaceUnsupportedKind::BinaryDocument),
        ("Katana://new", WorkspaceUnsupportedKind::VirtualPath),
    ] {
        with_fixture(|f| unsupported(f, name, kind))?;
    }
    Ok(())
}

fn unsupported(f: &mut BFixture, name: &str, kind: WorkspaceUnsupportedKind) -> TestResult {
    let old = f.seed_active()?;
    let bad = if kind == WorkspaceUnsupportedKind::VirtualPath {
        name.into()
    } else {
        f.write(name, &[255])?
    };
    let tail = f.path("tail.md");
    let members = vec![bad.clone(), tail.clone()];
    let report = f.i5_create("unsupported", "", members.clone(), false);
    undelivered(&report);
    stages::success(&report.dispatch.save_before_open?);
    let first = report.dispatch.first.ok_or("first")?;
    assert!(
        matches!(first.outcome, DocumentSelectionOutcome::Unsupported(actual) if actual == kind)
    );
    assert!(first.append_save.is_none());
    assert!(first.unavailable.is_empty());
    assert_eq!(helpers::pending(f).as_slice(), std::slice::from_ref(&tail));
    stages::success(&saved(f.c_poll(false).selection.ok_or("poll")?)?);
    helpers::with_groups_expanded(
        f,
        &[(old, false), (tail, false)],
        Some(0),
        initial_groups_plus(&report.group_id, "unsupported", "", &members),
        &expected::ancestors(&bad),
    )
}

#[path = "failures/save.rs"]
mod save;
