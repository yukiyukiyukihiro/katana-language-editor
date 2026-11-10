use super::{
    BFixture, DocumentSelectionOutcome, TestResult, capture::Slots, disk, expected, helpers, six,
    stages, with_fixture,
};
use crate::text_document_registry::direct_selection::fixture::Records;
use std::fs;

#[test]
fn direct_restore_empty_is_zero_saves_even_with_existing_recent_free_records() -> TestResult {
    with_fixture(|f| {
        let old = f.seed_active()?;
        stages::success(&f.c_add("unknown", vec![], false).save_before_open?);
        let before = Slots::new(f);
        let bytes = disk(f)?;
        f.nav.pending_document_loads.push_back(old);
        assert!(f.c_restore(false).is_none());
        before.check(f, &[0], &[false], None)?;
        assert_eq!(disk(f)?, bytes);
        assert_eq!(helpers::pending(f).len(), 1);
        assert_eq!(f.nav.scroll_to_line(), Some(37));
        Ok(())
    })
}

#[test]
fn direct_restore_new_append_and_final_save_are_distinct_real_reports_both_pins() -> TestResult {
    for pin in [false, true] {
        with_fixture(|f| new_success(f, pin))?;
    }
    Ok(())
}

fn new_success(f: &mut BFixture, pin: bool) -> TestResult {
    let old = f.seed_active()?;
    let path = f.write("restore.md", b"restore body")?;
    Records::recent(&mut f.nav.registry, &path, pin);
    let report = f.c_restore(true).ok_or("restore")?;
    assert!(matches!(
        report.selection.outcome,
        DocumentSelectionOutcome::OpenedText
    ));
    stages::success(&report.selection.append_save.ok_or("B append SAVE")??);
    stages::success(&report.final_save?);
    let tabs = if pin {
        vec![(path.clone(), true), (old, false)]
    } else {
        vec![(old, false), (path.clone(), false)]
    };
    helpers::all(
        f,
        &tabs,
        Some(if pin { 0 } else { 1 }),
        &expected::ancestors(&path),
    )?;
    assert!(Records::capture(&f.nav.registry).recent.is_empty());
    assert_eq!(fs::read(&path)?, b"restore body");
    assert!(f.nav.active_host().ok_or("host")?.state().read_only);
    assert!(f.nav.search_modal_open());
    Ok(())
}

#[test]
fn direct_restore_new_failures_still_sort_preserve_active_pop_and_final_save_once() -> TestResult {
    for name in ["new-missing.md", "directory.md", "invalid-new.md"] {
        for pin in [false, true] {
            with_fixture(|f| new_failure(f, name, pin))?;
        }
    }
    Ok(())
}

fn new_failure(f: &mut BFixture, name: &str, pin: bool) -> TestResult {
    let six = six::seed(f, false)?;
    fs::create_dir(f.path("directory.md"))?;
    f.write("invalid-new.md", &[255])?;
    let path = f.path(name);
    Records::recent(&mut f.nav.registry, &path, pin);
    let before = Slots::new(f);
    let report = f.c_restore(false).ok_or("restore")?;
    super::status::markers(&report.selection, false);
    assert!(matches!(
        report.selection.outcome,
        DocumentSelectionOutcome::ForegroundLoadFailed(_error)
    ));
    assert!(report.selection.append_save.is_none());
    stages::success(&report.final_save?);
    before.check(
        f,
        &[0, 5, 1, 2, 3, 4],
        &[true, true, false, false, false, false],
        None,
    )?;
    assert_eq!(Records::capture(&f.nav.registry).active, Some(5));
    assert_eq!(f.nav.active_path(), Some(six.paths[4].as_path()));
    assert_eq!(f.nav.scroll_to_line(), Some(37));
    failure_json(f, &six, &path)?;
    six.recent_with_target(f, false);
    six.bytes()?;
    Ok(())
}

fn failure_json(f: &BFixture, six: &six::Six, path: &std::path::Path) -> TestResult {
    let tabs = [0, 5, 1, 2, 3, 4]
        .iter()
        .enumerate()
        .map(|(i, s)| (six.paths[*s].clone(), i < 2))
        .collect::<Vec<_>>();
    helpers::all(f, &tabs, Some(5), &expected::ancestors(path))
}

#[test]
fn direct_restore_loaded_deleted_disk_reuses_readonly_host_opposite_policy() -> TestResult {
    with_fixture(|f| {
        let path = f.write("readonly.md", b"readonly")?;
        f.nav.select_filename(&path, true)?;
        let host = f.nav.active_host().ok_or("host")?.clone();
        let before = super::HostCapture::new(&host);
        Records::recent(&mut f.nav.registry, &path, true);
        fs::remove_file(&path)?;
        let report = f.c_restore(false).ok_or("restore")?;
        assert!(matches!(
            report.selection.outcome,
            DocumentSelectionOutcome::ReusedText
        ));
        assert!(report.selection.append_save.is_none());
        stages::success(&report.final_save?);
        before.unchanged(f.nav.active_host().ok_or("current host")?)?;
        assert_eq!(f.nav.registry.is_pinned(0), Some(true));
        helpers::all(
            f,
            &[(path, true)],
            Some(0),
            &expected::ancestors(&f.path("readonly.md")),
        )
    })
}
