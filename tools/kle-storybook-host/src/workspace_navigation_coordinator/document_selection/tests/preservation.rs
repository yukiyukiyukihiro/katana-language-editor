use super::super::{DocumentSelectionOutcome, SelectionIntent};
use super::{
    snapshot::Snapshot,
    support::{Fixture, TestResult, with_fixture},
};
use crate::{FunctionalEditorHost, HostError};
use katana_language_editor::editing::{ByteSelection, EditTransaction, EditingError};
use std::fs;

pub(super) fn edit(host: &FunctionalEditorHost, text: &str) -> Result<(), HostError> {
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    let transaction = EditTransaction::new(state.snapshot(), text, ByteSelection::new(4, 1))?;
    state.apply_transaction(transaction)?;
    Ok(())
}

pub(super) fn prepare(host: &FunctionalEditorHost) -> TestResult {
    edit(host, "first")?;
    edit(host, "second")?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    state.undo()?;
    state.prepare_save()?;
    state.search.as_mut().ok_or("search")?.query = "first".into();
    state.refresh_search()?;
    state.search_visible = true;
    state.search_navigation.activate(&(1..3))?;
    drop(state);
    host.allocate_projection_revision()?;
    *host.effect_error_slot().borrow_mut() = Some("retained effect".into());
    Ok(())
}

pub(super) fn reject_readonly(host: &FunctionalEditorHost) -> TestResult {
    let before = host.state();
    let error = edit(host, "blocked").err().ok_or("readonly edit allowed")?;
    assert!(matches!(error, HostError::Editing(EditingError::ReadOnly)));
    assert!(matches!(
        host.shared().borrow_mut().prepare_save(),
        Err(HostError::Editing(EditingError::ReadOnly))
    ));
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn d15_d16_d17_all_loaded_state_both_rcs_history_policy_deleted_disk_preserved() -> TestResult {
    with_fixture(preserve_existing)
}

fn preserve_existing(f: &mut Fixture) -> TestResult {
    let dirty = f.seed_active()?;
    let canonical = fs::canonicalize(&dirty)?;
    let host = f.nav.active_host().ok_or("dirty host")?.clone();
    prepare(&host)?;
    let readonly_path = f.write("readonly.md", b"readonly")?;
    f.nav.select_filename(&readonly_path, true)?;
    let readonly = f.nav.active_host().ok_or("readonly host")?.clone();
    reject_readonly(&readonly)?;
    let before = Snapshot::capture(f);
    let background = f.path("background.md");
    super::support::saved(f.select(&background, SelectionIntent::Background, false))?;
    before.slots(f, 3)?;
    assert_eq!(fs::read(&dirty)?, b"alpha");
    fs::remove_file(&dirty)?;
    reuse_existing(f, &before, &dirty, &readonly_path)?;
    assert!(!dirty.try_exists()?);
    assert_eq!(fs::read(&readonly_path)?, b"readonly");
    verify_storage_and_history(&host, &dirty, &canonical)
}

fn reuse_existing(
    f: &mut Fixture,
    before: &Snapshot,
    dirty: &std::path::Path,
    readonly_path: &std::path::Path,
) -> TestResult {
    for intent in [SelectionIntent::Background, SelectionIntent::Foreground] {
        for (path, policy) in [(dirty, true), (readonly_path, false)] {
            let report = f.select(path, intent, policy);
            match intent {
                SelectionIntent::Foreground => assert!(matches!(
                    report.outcome,
                    DocumentSelectionOutcome::ReusedText
                )),
                SelectionIntent::Background => assert!(matches!(
                    report.outcome,
                    DocumentSelectionOutcome::BackgroundExisting
                )),
            }
            assert!(report.append_save.is_none());
            before.slots(f, 3)?;
        }
    }
    Ok(())
}

fn verify_storage_and_history(
    host: &FunctionalEditorHost,
    path: &std::path::Path,
    canonical: &std::path::Path,
) -> TestResult {
    let mut state = host.shared().borrow().clone();
    let error = state
        .storage
        .flush_save()
        .err()
        .ok_or("deleted storage write succeeded")?;
    let crate::StorageError::Io {
        path: actual,
        source,
    } = error
    else {
        return Err("lost IO error".into());
    };
    assert_eq!(actual, canonical);
    assert_eq!(source.kind(), std::io::ErrorKind::NotFound);
    fs::write(path, b"alpha")?;
    state.storage.flush_save()?;
    assert_eq!(fs::read(path)?, b"first");
    assert_eq!(host.shared().borrow().storage.text(), "alpha");
    assert!(host.shared().borrow().storage.has_pending_save());
    roundtrip(host)
}

pub(super) fn roundtrip(host: &FunctionalEditorHost) -> TestResult {
    host.shared().borrow_mut().redo()?;
    assert_eq!(host.state().text, "second");
    host.shared().borrow_mut().undo()?;
    assert_eq!(host.state().text, "first");
    assert_eq!(host.state().selection, ByteSelection::new(4, 1));
    Ok(())
}
