use super::{TestResult, persistence};
use crate::{SaveFailure, SaveOutcome, SaveStage, WorkspaceSaveReport};
use std::path::Path;

pub(super) fn success(report: &WorkspaceSaveReport) {
    persistence::success(report);
}

pub(super) fn failed(report: &WorkspaceSaveReport, stage: SaveStage, path: &Path) -> TestResult {
    assert_eq!(report.attempts.len(), 11);
    let found = report
        .attempts
        .iter()
        .find(|a| a.stage == stage)
        .ok_or("stage missing")?;
    let SaveOutcome::Failed(SaveFailure::Io {
        path: actual,
        source,
    }) = &found.outcome
    else {
        return Err("typed real IO failure missing".into());
    };
    assert_eq!(actual, path);
    assert_ne!(source.kind(), std::io::ErrorKind::NotFound);
    assert_eq!(report.attempts[0].stage, SaveStage::SettingsSerialize);
    assert_eq!(report.attempts[10].stage, SaveStage::V2Write);
    for attempt in &report.attempts {
        if attempt.stage != stage {
            assert!(matches!(attempt.outcome, SaveOutcome::Succeeded));
        }
    }
    Ok(())
}
