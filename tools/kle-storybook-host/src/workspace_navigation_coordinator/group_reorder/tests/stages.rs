use crate::{SaveFailure, SaveOutcome, SaveSkip, SaveStage, WorkspaceSaveReport};
use SaveStage::{GlobalDecision, GlobalPrepareDir, GlobalSerialize, GlobalWrite};
use SaveStage::{SettingsPrepareDir, SettingsSerialize, SettingsWrite, WorkspaceDecision};
use SaveStage::{V2PrepareDir, V2Serialize, V2Write};

pub const ALL: [SaveStage; 11] = [
    SettingsSerialize,
    SettingsPrepareDir,
    SettingsWrite,
    WorkspaceDecision,
    GlobalDecision,
    GlobalPrepareDir,
    GlobalSerialize,
    GlobalWrite,
    V2Serialize,
    V2PrepareDir,
    V2Write,
];

pub(super) fn success(report: &WorkspaceSaveReport) {
    order(report, &ALL);
    assert!(
        report
            .attempts
            .iter()
            .all(|a| matches!(a.outcome, SaveOutcome::Succeeded))
    );
}

fn order(report: &WorkspaceSaveReport, stages: &[SaveStage]) {
    assert_eq!(
        report.attempts.iter().map(|a| a.stage).collect::<Vec<_>>(),
        stages
    );
    for stage in stages {
        assert_eq!(
            report.attempts.iter().filter(|a| a.stage == *stage).count(),
            1
        );
    }
}

pub(super) fn failed(report: &WorkspaceSaveReport, stage: SaveStage) {
    order(report, &ALL);
    for attempt in &report.attempts {
        if attempt.stage == stage {
            assert!(matches!(
                attempt.outcome,
                SaveOutcome::Failed(SaveFailure::Io { .. })
            ));
        } else {
            assert!(matches!(attempt.outcome, SaveOutcome::Succeeded));
        }
    }
}

pub(super) fn skipped(report: &WorkspaceSaveReport, reason: SaveSkip) {
    let expected = if reason == SaveSkip::UnregisteredWorkspace {
        vec![
            ALL[0], ALL[1], ALL[2], ALL[3], ALL[4], ALL[8], ALL[9], ALL[10],
        ]
    } else {
        ALL[..4].to_vec()
    };
    order(report, &expected);
    let skipped_stage = if reason == SaveSkip::UnregisteredWorkspace {
        GlobalDecision
    } else {
        WorkspaceDecision
    };
    for attempt in &report.attempts {
        if attempt.stage == skipped_stage {
            assert!(matches!(attempt.outcome, SaveOutcome::Skipped(r) if r == reason));
        } else {
            assert!(matches!(attempt.outcome, SaveOutcome::Succeeded));
        }
    }
}
