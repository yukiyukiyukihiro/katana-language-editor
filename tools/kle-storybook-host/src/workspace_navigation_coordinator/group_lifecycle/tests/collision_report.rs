use super::collision_paths::Target;
use super::stages;
use crate::{SaveFailure, SaveOutcome, SaveSkip, SaveStage, WorkspaceSaveReport};

pub(super) fn assert_report(report: &WorkspaceSaveReport, target: Target, mkdir: bool) {
    if !mkdir {
        stages::failed(report, target.stage());
        return;
    }
    stages::order(report, &stages::ALL);
    for attempt in &report.attempts {
        let failed = failures(target).contains(&attempt.stage);
        let skipped = skips(target).contains(&attempt.stage);
        if failed {
            assert!(matches!(
                attempt.outcome,
                SaveOutcome::Failed(SaveFailure::Io { .. })
            ));
        } else if skipped {
            assert!(matches!(
                attempt.outcome,
                SaveOutcome::Skipped(SaveSkip::PriorFailure)
            ));
        } else {
            assert!(matches!(attempt.outcome, SaveOutcome::Succeeded));
        }
    }
}

fn failures(target: Target) -> Vec<SaveStage> {
    match target {
        Target::Settings => vec![SaveStage::SettingsPrepareDir, SaveStage::V2PrepareDir],
        Target::Global => vec![SaveStage::GlobalPrepareDir],
        Target::V2 => vec![SaveStage::V2PrepareDir],
    }
}

fn skips(target: Target) -> Vec<SaveStage> {
    match target {
        Target::Settings => vec![SaveStage::SettingsWrite, SaveStage::V2Write],
        Target::Global => vec![SaveStage::GlobalSerialize, SaveStage::GlobalWrite],
        Target::V2 => vec![SaveStage::V2Write],
    }
}

pub(super) fn settings_error(report: &WorkspaceSaveReport, error: &Option<String>) {
    let expected = report.attempts.iter().find_map(|attempt| {
        if matches!(
            attempt.stage,
            SaveStage::SettingsPrepareDir | SaveStage::SettingsWrite
        ) && let SaveOutcome::Failed(failure) = &attempt.outcome
        {
            return Some(failure.to_string());
        }
        None
    });
    assert_eq!(*error, expected);
}
