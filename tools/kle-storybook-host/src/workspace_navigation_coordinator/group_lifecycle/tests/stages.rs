use crate::{SaveOutcome, SaveSkip, SaveStage, WorkspaceSaveReport};

pub const ALL: [SaveStage; 11] = [
    SaveStage::SettingsSerialize,
    SaveStage::SettingsPrepareDir,
    SaveStage::SettingsWrite,
    SaveStage::WorkspaceDecision,
    SaveStage::GlobalDecision,
    SaveStage::GlobalPrepareDir,
    SaveStage::GlobalSerialize,
    SaveStage::GlobalWrite,
    SaveStage::V2Serialize,
    SaveStage::V2PrepareDir,
    SaveStage::V2Write,
];

pub(super) fn assert_stage_once(report: &WorkspaceSaveReport, stage: SaveStage) {
    assert_eq!(
        report.attempts.iter().filter(|a| a.stage == stage).count(),
        1
    );
}

pub(super) fn success(report: &WorkspaceSaveReport) {
    order(report, &ALL);
    assert!(
        report
            .attempts
            .iter()
            .all(|a| matches!(a.outcome, SaveOutcome::Succeeded))
    );
}

pub(super) fn order(report: &WorkspaceSaveReport, expected: &[SaveStage]) {
    assert_stage_once(report, SaveStage::SettingsSerialize);
    assert_eq!(
        report.attempts.iter().map(|a| a.stage).collect::<Vec<_>>(),
        expected
    );
}

pub(super) fn failed(report: &WorkspaceSaveReport, stage: SaveStage) {
    order(report, &ALL);
    for attempt in &report.attempts {
        if attempt.stage == stage {
            assert!(matches!(
                attempt.outcome,
                SaveOutcome::Failed(crate::SaveFailure::Io { .. })
            ));
        } else {
            assert!(matches!(attempt.outcome, SaveOutcome::Succeeded));
        }
    }
}

pub(super) fn skipped(report: &WorkspaceSaveReport, reason: SaveSkip) {
    let expected = match reason {
        SaveSkip::NoWorkspace | SaveSkip::TemporaryWorkspace => &ALL[..4],
        SaveSkip::UnregisteredWorkspace => &[
            ALL[0], ALL[1], ALL[2], ALL[3], ALL[4], ALL[8], ALL[9], ALL[10],
        ],
        SaveSkip::PriorFailure => &[],
    };
    order(report, expected);
    for attempt in &report.attempts {
        let workspace = attempt.stage == SaveStage::WorkspaceDecision;
        let global = attempt.stage == SaveStage::GlobalDecision;
        if workspace && reason != SaveSkip::UnregisteredWorkspace
            || global && reason == SaveSkip::UnregisteredWorkspace
        {
            assert!(matches!(attempt.outcome, SaveOutcome::Skipped(r) if r == reason));
        } else {
            assert!(matches!(attempt.outcome, SaveOutcome::Succeeded));
        }
    }
}
