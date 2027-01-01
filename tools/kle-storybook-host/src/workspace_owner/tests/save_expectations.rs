use super::{
    TestResult,
    fixture::{Fixture, OPAQUE_SETTINGS_NUMBER},
};
use crate::{
    DocumentAdmissionError, SaveFailure, SaveOutcome, SaveSkip, SaveStage, WorkspaceSaveReport,
};
use serde_json::{Value, json};
use std::fs;

pub(super) const SESSION_VERSION: u32 = 2;

pub(super) fn unregistered(
    result: &Result<WorkspaceSaveReport, DocumentAdmissionError>,
) -> TestResult {
    report(result.as_ref().map_err(|error| error.clone())?, false, None);
    Ok(())
}

pub(super) fn unregistered_close(
    result: &Option<Result<WorkspaceSaveReport, DocumentAdmissionError>>,
) -> TestResult {
    unregistered(result.as_ref().ok_or("missing close save")?)
}

const SUCCESS_STAGES: &[SaveStage] = &[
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
const UNREGISTERED_STAGES: &[SaveStage] = &[
    SaveStage::SettingsSerialize,
    SaveStage::SettingsPrepareDir,
    SaveStage::SettingsWrite,
    SaveStage::WorkspaceDecision,
    SaveStage::GlobalDecision,
    SaveStage::V2Serialize,
    SaveStage::V2PrepareDir,
    SaveStage::V2Write,
];

pub(super) fn report(report: &WorkspaceSaveReport, registered: bool, failed: Option<SaveStage>) {
    let stages = if registered {
        SUCCESS_STAGES
    } else {
        UNREGISTERED_STAGES
    };
    assert_eq!(
        report.attempts.iter().map(|a| a.stage).collect::<Vec<_>>(),
        stages
    );
    for attempt in &report.attempts {
        if Some(attempt.stage) == failed {
            assert!(matches!(
                attempt.outcome,
                SaveOutcome::Failed(SaveFailure::Io { .. })
            ));
        } else if attempt.stage == SaveStage::GlobalDecision && !registered {
            assert!(matches!(
                attempt.outcome,
                SaveOutcome::Skipped(SaveSkip::UnregisteredWorkspace)
            ));
        } else {
            assert!(
                matches!(attempt.outcome, SaveOutcome::Succeeded),
                "{attempt:?}"
            );
        }
    }
}

pub(super) fn files(f: &Fixture, settings: &Value, global: &Value, session: &Value) -> TestResult {
    let root = f.directory.path();
    assert_eq!(read(root.join("settings.json"))?, *settings);
    assert_eq!(read(root.join("global.json"))?, *global);
    assert_eq!(f.owner.view().settings.settings(), *settings);
    assert_eq!(f.owner.view().settings.global(), *global);
    let path = f.owner.context.store.workspace_state_path(root)?;
    assert_eq!(read(path)?, *session);
    assert!(f.owner.view().settings_save_error.is_none());
    Ok(())
}

pub(super) fn read(path: std::path::PathBuf) -> TestResult<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

pub(super) fn global(f: &Fixture, active: bool) -> Value {
    let root = f.directory.path();
    json!({"persisted":[root], "histories":["keep"], "open_workspace_tabs":[root],
        "active_workspace":if active { json!(root) } else { Value::Null },
        "future":{"keep":[true,null]}})
}

pub(super) fn settings(f: &Fixture, tabs: &[usize], raw: Option<usize>, policy: Value) -> Value {
    let paths: Vec<_> = tabs.iter().map(|&i| &f.paths[i]).collect();
    json!({"workspace":{"open_tabs":paths, "active_tab_idx":raw},
        "behavior":policy, "keep":{"opaque":[OPAQUE_SETTINGS_NUMBER,"x"]}})
}

pub(super) fn session(
    f: &Fixture,
    tabs: &[(usize, bool)],
    active: Option<usize>,
    groups: Value,
) -> Value {
    let tabs: Vec<_> = tabs
        .iter()
        .map(|&(i, pinned)| json!({"path":f.paths[i], "pinned":pinned}))
        .collect();
    json!({"version":SESSION_VERSION,"tabs":tabs,"active_path":active.map(|i| &f.paths[i]),
        "expanded_directories":[],"groups":groups})
}

pub(super) fn group(f: &Fixture, members: &[usize]) -> Value {
    let members: Vec<_> = members.iter().map(|&i| &f.paths[i]).collect();
    json!([{"id":"g","name":"Group","color_hex":"#112233",
        "collapsed":false,"members":members}])
}
