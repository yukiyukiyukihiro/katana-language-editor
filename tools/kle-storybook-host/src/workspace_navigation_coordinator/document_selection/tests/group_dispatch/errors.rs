use super::{
    BFixture, DocumentSelectionOutcome, TestResult, expected, helpers, literals, read, saved,
    stages, with_fixture,
};
use crate::{AppGroupStore, SaveOutcome, SaveStage};
use std::{fs, path::PathBuf};

#[test]
fn d22_save0_and_append_failures_never_abort_first_enqueue_or_later_poll() -> TestResult {
    for stage in [
        SaveStage::SettingsWrite,
        SaveStage::GlobalWrite,
        SaveStage::V2Write,
    ] {
        with_fixture(|f| collision(f, stage))?;
    }
    Ok(())
}

fn collision(f: &mut BFixture, stage: SaveStage) -> TestResult {
    let old = f.seed_active()?;
    let blocked = collision_path(f, stage)?;
    if blocked.try_exists()? {
        fs::remove_file(&blocked)?;
    }
    fs::create_dir_all(&blocked)?;
    let first = f.write("first.md", b"first bytes")?;
    let rest = f.path("rest.md");
    let add = f.c_add("unknown", vec![first.clone(), rest.clone()], false);
    stages::failed(&add.save_before_open?, stage, &blocked)?;
    failed_append(add.first.ok_or("first")?, stage, &blocked)?;
    assert_eq!(helpers::pending(f), vec![rest.clone()]);
    assert_eq!(f.nav.active_path(), Some(first.as_path()));
    let poll = f.c_poll(true);
    assert!(poll.repaint_required);
    stages::failed(&saved(poll.selection.ok_or("poll")?)?, stage, &blocked)?;
    let tabs = vec![(old, false), (first.clone(), false), (rest, false)];
    files(f, stage, &tabs, &first)?;
    assert_eq!(f.error.is_some(), stage == SaveStage::SettingsWrite);
    recover(f, &blocked, tabs, &first)?;
    assert_eq!(fs::read(first)?, b"first bytes");
    Ok(())
}

fn collision_path(f: &BFixture, stage: SaveStage) -> TestResult<PathBuf> {
    match stage {
        SaveStage::SettingsWrite => Ok(f.path("settings/settings.json")),
        SaveStage::GlobalWrite => Ok(f.path("global/workspace.json")),
        SaveStage::V2Write => f.session_path(),
        other => Err(format!("unsupported collision {other:?}").into()),
    }
}

fn files(
    f: &BFixture,
    failed: SaveStage,
    tabs: &[(PathBuf, bool)],
    active: &std::path::Path,
) -> TestResult {
    let paths = tabs.iter().map(|(p, _pin)| p.clone()).collect::<Vec<_>>();
    let settings = expected::settings(&paths, Some(1));
    assert_eq!(f.documents.settings(), settings);
    if failed != SaveStage::SettingsWrite {
        assert_eq!(read(&f.path("settings/settings.json"))?, settings);
    }
    let global: serde_json::Value = serde_json::from_str(literals::GLOBAL_AFTER)?;
    assert_eq!(f.documents.global(), global);
    if failed != SaveStage::GlobalWrite {
        assert_eq!(read(&f.path("global/workspace.json"))?, global);
    }
    if failed != SaveStage::V2Write {
        expected::assert_session(
            f,
            expected::session(tabs, Some(active), &expected::ancestors(active)),
        )?;
    }
    Ok(())
}

fn recover(
    f: &mut BFixture,
    blocked: &std::path::Path,
    mut tabs: Vec<(PathBuf, bool)>,
    first: &std::path::Path,
) -> TestResult {
    fs::remove_dir(blocked)?;
    let next = f.path("after.md");
    f.nav.pending_document_loads.push_back(next.clone());
    stages::success(&saved(f.c_poll(false).selection.ok_or("recovery poll")?)?);
    tabs.push((next, false));
    helpers::all(f, &tabs, Some(1), &expected::ancestors(first))
}

#[test]
fn d22_parent_regular_file_failure_preserves_bytes_but_global_and_dispatch_continue() -> TestResult
{
    with_fixture(|f| {
        fs::write(f.path("blocker"), b"ordinary parent")?;
        f.store = AppGroupStore::new(
            f.path("blocker/settings.json"),
            f.path("global/workspace.json"),
        );
        let first = f.write("first.md", b"first")?;
        let add = f.c_add("unknown", vec![first.clone(), f.path("tail.md")], false);
        let save0 = add.save_before_open?;
        parent_failures(&save0);
        assert!(matches!(
            add.first.ok_or("first")?.outcome,
            DocumentSelectionOutcome::OpenedText
        ));
        assert_eq!(helpers::pending(f).len(), 1);
        assert_eq!(fs::read(f.path("blocker"))?, b"ordinary parent");
        assert!(f.error.is_some());
        assert_eq!(f.nav.active_path(), Some(first.as_path()));
        Ok(())
    })
}

fn failed_append(
    report: crate::DocumentSelectionReport,
    stage: SaveStage,
    blocked: &std::path::Path,
) -> TestResult {
    assert!(matches!(
        report.outcome,
        DocumentSelectionOutcome::OpenedText
    ));
    stages::failed(&report.append_save.ok_or("append SAVE")??, stage, blocked)
}

fn parent_failures(save: &crate::WorkspaceSaveReport) {
    for stage in [SaveStage::SettingsPrepareDir, SaveStage::V2PrepareDir] {
        assert!(
            save.attempts
                .iter()
                .any(|a| a.stage == stage && matches!(&a.outcome, SaveOutcome::Failed(_error)))
        );
    }
    assert!(
        save.attempts
            .iter()
            .any(|a| a.stage == SaveStage::GlobalWrite
                && matches!(&a.outcome, SaveOutcome::Succeeded))
    );
}
