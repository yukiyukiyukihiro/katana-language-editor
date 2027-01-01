use super::*;
use fixture::{snapshot, with_fixture};

#[test]
fn no_workspace_and_temporary_preserve_existing_global_and_session_bytes() -> TestResult {
    for temporary in [false, true] {
        with_fixture(|fixture| {
            fs::create_dir_all(fixture.root.join("settings/workspaces"))?;
            fs::write(fixture.session_path(), b"session sentinel\n")?;
            let bytes = fs::read(&fixture.store.global_path)?;
            let global = fixture.documents.global();
            set_skip(fixture, temporary);
            let report = fixture.literal(&snapshot())?;
            assert!(succeeded(&report, SaveStage::SettingsWrite));
            assert_eq!(fs::read(&fixture.store.global_path)?, bytes);
            assert_eq!(fixture.documents.global(), global);
            assert_eq!(fs::read(fixture.session_path())?, b"session sentinel\n");
            assert_eq!(report.attempts.len(), 4);
            assert!(skipped(
                &report,
                SaveStage::WorkspaceDecision,
                reason(temporary)
            ));
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn skipped_absent_files_remain_absent() -> TestResult {
    for temporary in [false, true] {
        with_fixture(|fixture| {
            fs::rename(
                &fixture.store.global_path,
                fixture.root.join("global.before"),
            )?;
            set_skip(fixture, temporary);
            let report = fixture.literal(&snapshot())?;
            assert!(succeeded(&report, SaveStage::SettingsWrite));
            assert!(!fixture.store.global_path.exists());
            assert!(!fixture.session_path().exists());
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn unregistered_global_is_untouched_while_session_uses_settings_parent() -> TestResult {
    with_fixture(|fixture| {
        fixture.workspace.root = Some("other".into());
        let bytes = fs::read(&fixture.store.global_path)?;
        let global = fixture.documents.global();
        let report = fixture.literal(&snapshot())?;
        assert!(skipped(
            &report,
            SaveStage::GlobalDecision,
            SaveSkip::UnregisteredWorkspace
        ));
        assert!(succeeded(&report, SaveStage::V2Write));
        assert_eq!(fs::read(&fixture.store.global_path)?, bytes);
        assert_eq!(fixture.documents.global(), global);
        let path = fixture.store.workspace_state_path(Path::new("other"))?;
        assert!(path.starts_with(fixture.root.join("settings/workspaces")));
        assert!(!fixture.root.join("global/workspaces").exists());
        assert!(path.is_file());
        Ok(())
    })
}

fn set_skip(fixture: &mut fixture::Fixture, temporary: bool) {
    fixture.workspace.temporary = temporary;
    if !temporary {
        fixture.workspace.root = None;
    }
}

fn reason(temporary: bool) -> SaveSkip {
    if temporary {
        SaveSkip::TemporaryWorkspace
    } else {
        SaveSkip::NoWorkspace
    }
}
