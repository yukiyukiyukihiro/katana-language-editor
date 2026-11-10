use super::super::close_cases;
use super::{
    Fixture, TestResult, Value, WorkspaceSaveReport, case_support, expected_files, fs,
    queued_session, save_expectations,
};

pub(super) fn settings_write() -> TestResult {
    let mut f = case_support::prepared(Some(true))?;
    let root = f.directory.path();
    let settings = root.join("settings.json");
    let backup = root.join("settings.before.json");
    fs::rename(&settings, &backup)?;
    fs::create_dir(&settings)?;
    let expected_error = fs::write(&settings, b"blocked probe")
        .err()
        .ok_or("writable directory")?;
    let before = fs::read(&backup)?;
    let expanded = queued_session::expected_expanded(root);
    queued_session::assert_expanded(&f, &expanded)?;
    let expected = expected_files(&f, &close_cases::INVALID_PIN, &expanded);
    let op = f.owner.toggle_pin(close_cases::INVALID_INDEX)?;
    assert_eq!(op.outcome.pinned, None);
    assert_eq!(op.binding_epoch?, 0);
    let saved = op.outcome.persistence?;
    save_expectations::report(&saved, true, Some(crate::SaveStage::SettingsWrite));
    assert_io_error(&saved, &settings, expected_error.kind())?;
    assert_io_files(&f, &expected, &before)
}

fn assert_io_files(f: &Fixture, expected: &(Value, Value, Value), before: &[u8]) -> TestResult {
    let root = f.directory.path();
    let settings = root.join("settings.json");
    let backup = root.join("settings.before.json");
    assert!(settings.is_dir());
    assert_eq!(fs::read(backup)?, before);
    assert_eq!(f.owner.view().settings.settings(), expected.0);
    assert_eq!(f.owner.view().settings.global(), expected.1);
    assert_eq!(
        save_expectations::read(root.join("global.json"))?,
        expected.1
    );
    let session = f.owner.context.store.workspace_state_path(root)?;
    assert_eq!(
        queued_session::normalized(save_expectations::read(session)?)?,
        queued_session::normalized(expected.2.clone())?
    );
    assert!(f.owner.view().settings_save_error.is_some());
    f.unchanged_hosts()
}

fn assert_io_error(
    report: &WorkspaceSaveReport,
    path: &std::path::Path,
    kind: std::io::ErrorKind,
) -> TestResult {
    let attempt = report
        .attempts
        .iter()
        .find(|a| a.stage == crate::SaveStage::SettingsWrite)
        .ok_or("settings write attempt missing")?;
    match &attempt.outcome {
        crate::SaveOutcome::Failed(crate::SaveFailure::Io {
            path: actual,
            source,
        }) => {
            assert_eq!(actual, path);
            assert_eq!(source.kind(), kind);
        }
        _ => return Err("actual I/O failure was hidden".into()),
    }
    Ok(())
}
