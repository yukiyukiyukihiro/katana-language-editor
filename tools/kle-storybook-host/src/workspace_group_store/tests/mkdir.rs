use super::*;
use fixture::{snapshot, with_fixture};

#[test]
fn settings_parent_file_fails_prepare_but_global_and_v2_are_still_attempted() -> TestResult {
    with_fixture(|fixture| {
        let parent = fixture.root.join("settings");
        fs::rename(&parent, fixture.root.join("settings.before"))?;
        fs::write(&parent, "blocker")?;
        let report = fixture.literal(&snapshot())?;
        assert!(failure(&report, SaveStage::SettingsPrepareDir));
        assert!(skipped(
            &report,
            SaveStage::SettingsWrite,
            SaveSkip::PriorFailure
        ));
        assert!(succeeded(&report, SaveStage::GlobalWrite));
        assert!(failure(&report, SaveStage::V2PrepareDir));
        assert!(fixture.error.is_some());
        fs::rename(&parent, fixture.root.join("settings.blocker"))?;
        let recovery = fixture.literal(&snapshot())?;
        assert!(succeeded(&recovery, SaveStage::SettingsWrite));
        assert!(succeeded(&recovery, SaveStage::V2Write));
        assert!(fixture.error.is_none());
        Ok(())
    })
}

#[test]
fn global_missing_parent_below_file_fails_prepare_before_serialize() -> TestResult {
    with_fixture(|fixture| {
        fs::write(fixture.root.join("blocker"), "blocker")?;
        fixture.store.global_path = fixture.root.join("blocker/missing/workspace.json");
        let report = fixture.literal(&snapshot())?;
        assert!(failure(&report, SaveStage::GlobalPrepareDir));
        assert!(skipped(
            &report,
            SaveStage::GlobalSerialize,
            SaveSkip::PriorFailure
        ));
        assert!(skipped(
            &report,
            SaveStage::GlobalWrite,
            SaveSkip::PriorFailure
        ));
        assert!(succeeded(&report, SaveStage::V2Write));
        assert_eq!(
            fixture.documents.global().get("active_workspace"),
            Some(&Value::String("a".into()))
        );
        recover_global_parent(fixture)
    })
}

fn recover_global_parent(fixture: &mut fixture::Fixture) -> TestResult {
    fs::rename(
        fixture.root.join("blocker"),
        fixture.root.join("global.blocker"),
    )?;
    let report = fixture.literal(&snapshot())?;
    assert!(succeeded(&report, SaveStage::GlobalWrite));
    assert_eq!(
        read_json(&fixture.store.global_path)?,
        fixture.documents.global()
    );
    Ok(())
}

#[test]
fn session_parent_file_fails_prepare_after_serialize_and_recovers() -> TestResult {
    with_fixture(|fixture| {
        fs::write(fixture.root.join("settings/workspaces"), "blocker")?;
        let report = fixture.literal(&snapshot())?;
        assert!(succeeded(&report, SaveStage::V2Serialize));
        assert!(failure(&report, SaveStage::V2PrepareDir));
        assert!(skipped(&report, SaveStage::V2Write, SaveSkip::PriorFailure));
        assert_eq!(
            read_json(&fixture.store.settings_path)?,
            fixture.documents.settings()
        );
        assert_eq!(
            read_json(&fixture.store.global_path)?,
            fixture.documents.global()
        );
        fs::rename(
            fixture.root.join("settings/workspaces"),
            fixture.root.join("session.blocker"),
        )?;
        let recovery = fixture.literal(&snapshot())?;
        assert!(succeeded(&recovery, SaveStage::V2Write));
        assert_eq!(
            read_json(&fixture.session_path())?,
            serde_json::from_str::<Value>(literals::SESSION_AFTER)?
        );
        Ok(())
    })
}
