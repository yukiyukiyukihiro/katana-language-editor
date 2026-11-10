use super::super::{DocumentSelectionOutcome, SelectionIntent};
use super::{
    expected,
    persistence::success,
    support::{Fixture, TestResult, read, saved, with_fixture},
};
use crate::{SaveFailure, SaveOutcome, SaveStage, WorkspaceSaveReport};
use std::{fs, path::PathBuf};

#[test]
fn append_save_real_directory_collision_keeps_selection_and_continues_later_stages() -> TestResult {
    for stage in [
        SaveStage::SettingsWrite,
        SaveStage::GlobalWrite,
        SaveStage::V2Write,
    ] {
        with_fixture(|f| collision(f, stage))?;
    }
    Ok(())
}

fn collision(f: &mut Fixture, stage: SaveStage) -> TestResult {
    let blocked = collision_path(f, stage)?;
    if blocked.try_exists()? {
        fs::remove_file(&blocked)?;
    }
    fs::create_dir_all(&blocked)?;
    let path = f.write("new/deep/document.md", b"source bytes")?;
    let report = f.select(&path, SelectionIntent::Foreground, false);
    assert!(matches!(
        report.outcome,
        DocumentSelectionOutcome::OpenedText
    ));
    let save = saved(report)?;
    failed(&save, stage, &blocked)?;
    assert_eq!(f.nav.active_path(), Some(path.as_path()));
    assert_eq!(f.nav.scroll_to_line(), None);
    assert_eq!(f.nav.open_count(), 1);
    assert_eq!(
        f.documents.settings(),
        expected::settings(std::slice::from_ref(&path), Some(0))
    );
    assert_other_files(f, stage, &path)?;
    assert_eq!(f.error.is_some(), stage == SaveStage::SettingsWrite);
    retry_save(f, &blocked, &path)
}

fn retry_save(f: &mut Fixture, blocked: &std::path::Path, path: &std::path::Path) -> TestResult {
    fs::remove_dir(blocked)?;
    let next = f.path("background.md");
    success(&saved(f.select(&next, SelectionIntent::Background, false))?);
    expected::all(
        f,
        &[(path.to_owned(), false), (next, false)],
        Some(0),
        &expected::ancestors(path),
    )?;
    assert_eq!(fs::read(path)?, b"source bytes");
    Ok(())
}

fn collision_path(f: &Fixture, stage: SaveStage) -> TestResult<PathBuf> {
    match stage {
        SaveStage::SettingsWrite => Ok(f.path("settings/settings.json")),
        SaveStage::GlobalWrite => Ok(f.path("global/workspace.json")),
        SaveStage::V2Write => f.session_path(),
        other => Err(format!("unexpected collision stage {other:?}").into()),
    }
}

fn failed(report: &WorkspaceSaveReport, stage: SaveStage, path: &std::path::Path) -> TestResult {
    assert_eq!(report.attempts.len(), 11);
    let attempt = report
        .attempts
        .iter()
        .find(|a| a.stage == stage)
        .ok_or("failed stage missing")?;
    let SaveOutcome::Failed(SaveFailure::Io {
        path: actual,
        source,
    }) = &attempt.outcome
    else {
        return Err("real IO error missing".into());
    };
    assert_eq!(actual, path);
    assert_ne!(source.kind(), std::io::ErrorKind::NotFound);
    for attempt in &report.attempts {
        if attempt.stage != stage {
            assert!(matches!(attempt.outcome, SaveOutcome::Succeeded));
        }
    }
    Ok(())
}

fn assert_other_files(f: &Fixture, failed: SaveStage, path: &std::path::Path) -> TestResult {
    let settings = expected::settings(&[path.to_owned()], Some(0));
    let global: serde_json::Value = serde_json::from_str(super::literals::GLOBAL_AFTER)?;
    assert_eq!(f.documents.global(), global);
    if failed != SaveStage::SettingsWrite {
        assert_eq!(read(&f.path("settings/settings.json"))?, settings);
    }
    if failed != SaveStage::GlobalWrite {
        assert_eq!(read(&f.path("global/workspace.json"))?, global);
    }
    if failed != SaveStage::V2Write {
        expected::assert_session(
            f,
            expected::session(
                &[(path.to_owned(), false)],
                Some(path),
                &expected::ancestors(path),
            ),
        )?;
    }
    Ok(())
}

#[test]
fn real_parent_file_collision_does_not_rollback_background_append_or_old_jump() -> TestResult {
    with_fixture(|f| {
        let active = f.seed_active()?;
        fs::write(f.path("blocker"), b"ordinary parent file")?;
        f.store = crate::AppGroupStore::new(
            f.path("blocker/settings.json"),
            f.path("global/workspace.json"),
        );
        let path = f.path("missing.md");
        let report = f.select(&path, SelectionIntent::Background, false);
        assert!(matches!(
            report.outcome,
            DocumentSelectionOutcome::AppendedUnloaded
        ));
        let save = saved(report)?;
        assert_parent_failures(&save);
        assert_eq!(f.nav.open_count(), 2);
        assert_eq!(f.nav.active_path(), Some(active.as_path()));
        assert_eq!(f.nav.scroll_to_line(), Some(37));
        assert!(f.error.is_some());
        assert!(!path.try_exists()?);
        assert_eq!(fs::read(f.path("blocker"))?, b"ordinary parent file");
        Ok(())
    })
}

fn assert_parent_failures(save: &WorkspaceSaveReport) {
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
