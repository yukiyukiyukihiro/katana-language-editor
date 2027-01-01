use super::*;
use fixture::{snapshot, with_fixture};

#[test]
fn complete_documents_match_manual_full_values_and_independent_masks() -> TestResult {
    with_fixture(|fixture| {
        let settings = read_json(&fixture.store.settings_path)?;
        let global = read_json(&fixture.store.global_path)?;
        assert_eq!(
            settings,
            serde_json::from_str::<Value>(literals::SETTINGS_BEFORE)?
        );
        assert_eq!(
            global,
            serde_json::from_str::<Value>(literals::GLOBAL_BEFORE)?
        );
        assert_eq!(fixture.documents.settings(), settings);
        assert_eq!(fixture.documents.global(), global);
        let report = fixture.literal(&snapshot())?;
        assert_literal_files(fixture)?;
        assert_eq!(
            mask_settings(settings)?,
            mask_settings(fixture.documents.settings())?
        );
        assert_eq!(
            mask_global(global)?,
            mask_global(fixture.documents.global())?
        );
        assert!(fixture.error.is_none());
        assert_success_order(&report);
        Ok(())
    })
}

fn assert_literal_files(fixture: &fixture::Fixture) -> TestResult {
    let settings = serde_json::from_str::<Value>(literals::SETTINGS_AFTER)?;
    let global = serde_json::from_str::<Value>(literals::GLOBAL_AFTER)?;
    assert_eq!(read_json(&fixture.store.settings_path)?, settings);
    assert_eq!(fixture.documents.settings(), settings);
    assert_eq!(read_json(&fixture.store.global_path)?, global);
    assert_eq!(fixture.documents.global(), global);
    assert_eq!(
        read_json(&fixture.session_path())?,
        serde_json::from_str::<Value>(literals::SESSION_AFTER)?
    );
    assert_eq!(fs::read(fixture.root.join("A"))?, b"A disk");
    assert_eq!(fs::read(fixture.root.join("B"))?, b"B disk");
    Ok(())
}

pub(super) fn mask_settings(mut value: Value) -> TestResult<Value> {
    let workspace = value
        .get_mut("workspace")
        .and_then(Value::as_object_mut)
        .ok_or("workspace")?;
    workspace.remove("open_tabs");
    workspace.remove("active_tab_idx");
    Ok(value)
}

pub(super) fn mask_global(mut value: Value) -> TestResult<Value> {
    value
        .as_object_mut()
        .ok_or("global object")?
        .remove("active_workspace");
    Ok(value)
}

fn assert_success_order(report: &WorkspaceSaveReport) {
    use SaveStage::*;
    let actual: Vec<_> = report
        .attempts
        .iter()
        .map(|attempt| attempt.stage)
        .collect();
    assert_eq!(
        actual,
        [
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
            V2Write
        ]
    );
    assert!(
        report
            .attempts
            .iter()
            .all(|attempt| matches!(attempt.outcome, SaveOutcome::Succeeded))
    );
}
