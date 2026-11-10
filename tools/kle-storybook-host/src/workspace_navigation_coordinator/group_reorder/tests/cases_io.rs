use super::{
    TestResult, expected, filesystem::read_json, fixture::with_fixture, model, runner, stages,
};
use crate::{SaveFailure, SaveOutcome, SaveStage, TextReorderOutcome as Outcome};
use std::{fs, path::Path};

#[test]
fn j9_settings_directory_fails_without_rolling_back_later_saves() -> TestResult {
    with_fixture(|f| {
        f.b0()?;
        let expected = model::moved(f);
        let [settings, global, session] = f.destinations();
        collide(&settings)?;
        let report = runner::run(f, 1, 3, None, Outcome::MoveProcessed)?;
        assert_eq!(read_json(&global)?, expected::global(true)?);
        assert_eq!(read_json(&session)?, expected.session());
        let persistence = report.persistence?;
        stages::failed(&persistence, SaveStage::SettingsWrite);
        assert_failure(&persistence, SaveStage::SettingsWrite, &settings)?;
        let failure = persistence
            .attempts
            .iter()
            .find_map(|attempt| match &attempt.outcome {
                SaveOutcome::Failed(error) => Some(error.to_string()),
                _ => None,
            })
            .ok_or("settings failure missing")?;
        assert_eq!(f.error.as_deref(), Some(failure.as_str()));
        assert!(settings.is_dir());
        assert_eq!(f.documents.settings(), expected.settings());
        assert_eq!(f.documents.global(), expected::global(true)?);
        expected.assert_memory(f);
        expected::assert_preserved(f)
    })
}

#[test]
fn j10_global_directory_does_not_block_v2_or_retry_itself() -> TestResult {
    with_fixture(|f| {
        f.b0()?;
        let expected = model::skipped(f);
        let [settings, global, session] = f.destinations();
        collide(&global)?;
        let report = runner::run(f, 3, 0, None, Outcome::InvalidDifferentPositionSkipped)?;
        assert_eq!(read_json(&session)?, expected.session());
        assert_eq!(read_json(&settings)?, expected.settings());
        stages::failed(&report.persistence?, SaveStage::GlobalWrite);
        assert!(global.is_dir());
        assert_eq!(f.error, None);
        assert_eq!(f.documents.global(), expected::global(true)?);
        expected.assert_memory(f);
        fs::rename(&global, f.path("retired-global-collision"))?;
        let retry = runner::run(f, 3, 0, None, Outcome::InvalidDifferentPositionSkipped)?;
        stages::success(&retry.persistence?);
        expected.assert_saved(f)
    })
}

#[test]
fn j10_v2_directory_preserves_prior_full_settings_and_global_writes() -> TestResult {
    with_fixture(|f| {
        f.b0()?;
        let expected = model::same(f, false, false);
        let [settings, global, session] = f.destinations();
        collide(&session)?;
        let report = runner::run(f, 1, 1, Some(None), Outcome::SamePositionProcessed)?;
        assert_eq!(read_json(&settings)?, expected.settings());
        assert_eq!(read_json(&global)?, expected::global(true)?);
        stages::failed(&report.persistence?, SaveStage::V2Write);
        assert!(session.is_dir());
        assert_eq!(f.error, None);
        assert_eq!(f.documents.settings(), expected.settings());
        assert_eq!(f.documents.global(), expected::global(true)?);
        expected.assert_memory(f);
        fs::rename(&session, f.path("retired-v2-collision"))?;
        let retry = runner::run(f, 1, 1, Some(None), Outcome::SamePositionProcessed)?;
        stages::success(&retry.persistence?);
        expected.assert_saved(f)
    })
}

fn collide(path: &Path) -> TestResult {
    fs::rename(path, path.with_extension("old-bytes"))?;
    fs::create_dir(path)?;
    Ok(())
}

fn assert_failure(
    report: &crate::WorkspaceSaveReport,
    stage: SaveStage,
    path: &Path,
) -> TestResult {
    let attempt = report
        .attempts
        .iter()
        .find(|a| a.stage == stage)
        .ok_or("missing IO stage")?;
    assert!(
        matches!(&attempt.outcome, SaveOutcome::Failed(SaveFailure::Io {
        path: actual, .. }) if actual == path)
    );
    Ok(())
}
