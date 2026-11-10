use super::super::{
    BFixture, DocumentSelectionOutcome, TestResult, expected, helpers, initial_groups_plus, saved,
    stages, undelivered, with_fixture,
};
use crate::SaveStage;
use std::{fs, path::Path};

#[test]
fn i5_save0_and_append_write_failures_continue_first_and_old_pending_fifo() -> TestResult {
    for stage in [
        SaveStage::SettingsWrite,
        SaveStage::GlobalWrite,
        SaveStage::V2Write,
    ] {
        with_fixture(|f| save_failure(f, stage))?;
    }
    Ok(())
}

fn save_failure(f: &mut BFixture, stage: SaveStage) -> TestResult {
    let old = f.seed_active()?;
    let blocked = collide(f, stage)?;
    let first = f.write("first.md", b"first")?;
    let old_pending = f.path("old.md");
    let tail = f.path("tail.md");
    f.nav.pending_document_loads.push_back(old_pending.clone());
    let members = vec![first.clone(), tail.clone()];
    let report = f.i5_create("save-fail", "", members.clone(), false);
    undelivered(&report);
    stages::failed(&report.dispatch.save_before_open?, stage, &blocked)?;
    failed_open(report.dispatch.first.ok_or("first")?, stage, &blocked)?;
    assert_eq!(helpers::pending(f), [old_pending.clone(), tail.clone()]);
    failed_polls(f, [old_pending.clone(), tail.clone()], stage, &blocked)?;
    assert_eq!(f.nav.active_path(), Some(first.as_path()));
    assert_eq!(f.error.is_some(), stage == SaveStage::SettingsWrite);
    let tabs = [
        (old, false),
        (first.clone(), false),
        (old_pending, false),
        (tail, false),
    ];
    verify_documents(f, &tabs, &first, &report.group_id, &members)?;
    verify_files(f, stage, &tabs, &first, &report.group_id, &members)?;
    assert_eq!(fs::read(first)?, b"first");
    assert!(helpers::pending(f).is_empty());
    Ok(())
}

fn collide(
    f: &BFixture,
    stage: SaveStage,
) -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    let blocked = match stage {
        SaveStage::SettingsWrite => f.path("settings/settings.json"),
        SaveStage::GlobalWrite => f.path("global/workspace.json"),
        SaveStage::V2Write => f.session_path()?,
        _other => return Err("invalid collision stage".into()),
    };
    // tempfile所有のfixtureだけを衝突directoryに置き換え、実IOエラーを作る。
    if blocked.try_exists()? {
        fs::remove_file(&blocked)?;
    }
    fs::create_dir_all(&blocked)?;
    Ok(blocked)
}

fn failed_open(
    selected: crate::DocumentSelectionReport,
    stage: SaveStage,
    blocked: &Path,
) -> TestResult {
    assert!(matches!(
        selected.outcome,
        DocumentSelectionOutcome::OpenedText
    ));
    stages::failed(&selected.append_save.ok_or("append")??, stage, blocked)
}

fn failed_polls(
    f: &mut BFixture,
    paths: [std::path::PathBuf; 2],
    stage: SaveStage,
    blocked: &Path,
) -> TestResult {
    for path in paths {
        let poll = f.c_poll(true);
        assert_eq!(poll.popped, Some(path));
        assert!(poll.repaint_required);
        stages::failed(&saved(poll.selection.ok_or("poll")?)?, stage, blocked)?;
    }
    Ok(())
}

fn verify_files(
    f: &BFixture,
    stage: SaveStage,
    tabs: &[(std::path::PathBuf, bool)],
    first: &Path,
    id: &str,
    members: &[std::path::PathBuf],
) -> TestResult {
    if stage != SaveStage::SettingsWrite {
        assert_eq!(
            super::super::read(&f.path("settings/settings.json"))?,
            f.documents.settings()
        );
    }
    if stage != SaveStage::GlobalWrite {
        assert_eq!(
            super::super::read(&f.path("global/workspace.json"))?,
            f.documents.global()
        );
    }
    if stage != SaveStage::V2Write {
        let mut session = expected::session(tabs, Some(first), &expected::ancestors(first));
        session["groups"] = initial_groups_plus(id, "save-fail", "", members);
        expected::assert_session(f, session)?;
    }
    Ok(())
}

fn verify_documents(
    f: &BFixture,
    tabs: &[(std::path::PathBuf, bool)],
    first: &Path,
    id: &str,
    members: &[std::path::PathBuf],
) -> TestResult {
    let paths = tabs
        .iter()
        .map(|(path, _pin)| path.clone())
        .collect::<Vec<_>>();
    assert_eq!(f.documents.settings(), expected::settings(&paths, Some(1)));
    assert_eq!(
        f.documents.global(),
        serde_json::from_str::<serde_json::Value>(super::super::super::literals::GLOBAL_AFTER)?
    );
    assert_eq!(
        serde_json::to_value(f.groups.groups())?,
        initial_groups_plus(id, "save-fail", "", members)
    );
    assert_eq!(
        f.workspace.expanded_directories,
        expected::ancestors(first).into_iter().collect()
    );
    Ok(())
}
