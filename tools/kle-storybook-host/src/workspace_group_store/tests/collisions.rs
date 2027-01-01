use super::*;
use fixture::{snapshot, with_fixture};
use preservation::{mask_global, mask_settings};

#[test]
fn settings_write_collision_continues_and_recovery_alone_clears_error() -> TestResult {
    with_fixture(|fixture| {
        collide(
            &fixture.store.settings_path,
            &fixture.root.join("settings.before"),
        )?;
        let before = fixture.documents.settings();
        let report = fixture.literal(&snapshot())?;
        assert!(failure(&report, SaveStage::SettingsWrite));
        assert!(succeeded(&report, SaveStage::GlobalWrite));
        assert!(succeeded(&report, SaveStage::V2Write));
        assert!(fixture.store.settings_path.is_dir());
        assert_session_after(fixture)?;
        assert!(fixture.error.is_some());
        assert_eq!(
            fixture.documents.settings(),
            serde_json::from_str::<Value>(literals::SETTINGS_AFTER)?
        );
        assert_eq!(
            mask_settings(before)?,
            mask_settings(fixture.documents.settings())?
        );
        assert_eq!(
            read_json(&fixture.store.global_path)?,
            serde_json::from_str::<Value>(literals::GLOBAL_AFTER)?
        );
        recover_settings(fixture)
    })
}

#[test]
fn global_write_collision_preserves_memory_and_does_not_block_session() -> TestResult {
    with_fixture(|fixture| {
        collide(
            &fixture.store.global_path,
            &fixture.root.join("global.before"),
        )?;
        let before = fixture.documents.global();
        let report = fixture.literal(&snapshot())?;
        assert!(failure(&report, SaveStage::GlobalWrite));
        assert!(succeeded(&report, SaveStage::SettingsWrite));
        assert!(succeeded(&report, SaveStage::V2Write));
        assert!(fixture.store.global_path.is_dir());
        assert_settings_after(fixture)?;
        assert_session_after(fixture)?;
        assert_eq!(
            fixture.documents.global(),
            serde_json::from_str::<Value>(literals::GLOBAL_AFTER)?
        );
        assert_eq!(
            mask_global(before)?,
            mask_global(fixture.documents.global())?
        );
        assert!(fixture.error.is_none());
        recover_global(fixture)
    })
}

#[test]
fn session_write_collision_keeps_prior_saves_and_recovers() -> TestResult {
    with_fixture(|fixture| {
        fixture.literal(&snapshot())?;
        collide(
            &fixture.session_path(),
            &fixture.root.join("session.before"),
        )?;
        let report = fixture.literal(&snapshot())?;
        assert!(failure(&report, SaveStage::V2Write));
        assert!(fixture.session_path().is_dir());
        assert!(succeeded(&report, SaveStage::SettingsWrite));
        assert!(succeeded(&report, SaveStage::GlobalWrite));
        assert_eq!(
            read_json(&fixture.store.settings_path)?,
            fixture.documents.settings()
        );
        assert_eq!(
            read_json(&fixture.store.global_path)?,
            fixture.documents.global()
        );
        recover_session(fixture)
    })
}

fn collide(path: &Path, backup: &Path) -> TestResult {
    fs::rename(path, backup)?;
    fs::create_dir(path)?;
    Ok(())
}

fn recover_settings(fixture: &mut fixture::Fixture) -> TestResult {
    fs::rename(
        &fixture.store.settings_path,
        fixture.root.join("settings.collision"),
    )?;
    let report = fixture.literal(&snapshot())?;
    assert!(succeeded(&report, SaveStage::SettingsWrite));
    assert!(fixture.error.is_none());
    assert_eq!(
        read_json(&fixture.store.settings_path)?,
        serde_json::from_str::<Value>(literals::SETTINGS_AFTER)?
    );
    assert_session_after(fixture)?;
    Ok(())
}

fn recover_global(fixture: &mut fixture::Fixture) -> TestResult {
    fs::rename(
        &fixture.store.global_path,
        fixture.root.join("global.collision"),
    )?;
    let report = fixture.literal(&snapshot())?;
    assert!(succeeded(&report, SaveStage::GlobalWrite));
    assert_eq!(
        read_json(&fixture.store.global_path)?,
        fixture.documents.global()
    );
    assert_settings_after(fixture)?;
    assert_session_after(fixture)?;
    Ok(())
}

fn recover_session(fixture: &mut fixture::Fixture) -> TestResult {
    fs::rename(
        fixture.session_path(),
        fixture.root.join("session.collision"),
    )?;
    let report = fixture.literal(&snapshot())?;
    assert!(succeeded(&report, SaveStage::V2Write));
    assert_eq!(
        read_json(&fixture.session_path())?,
        serde_json::from_str::<Value>(literals::SESSION_AFTER)?
    );
    Ok(())
}

fn assert_settings_after(fixture: &fixture::Fixture) -> TestResult {
    assert_eq!(
        read_json(&fixture.store.settings_path)?,
        serde_json::from_str::<Value>(literals::SETTINGS_AFTER)?
    );
    Ok(())
}

fn assert_session_after(fixture: &fixture::Fixture) -> TestResult {
    assert_eq!(
        read_json(&fixture.session_path())?,
        serde_json::from_str::<Value>(literals::SESSION_AFTER)?
    );
    Ok(())
}
