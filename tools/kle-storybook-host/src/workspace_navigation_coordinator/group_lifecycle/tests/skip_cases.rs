use super::action_cases::{CASES, Case};
use super::support::{Fixture, TestResult, with_context};
use super::{close_fixture, expected, host_capture, literals, stages};
use crate::SaveSkip;
use std::fs;

#[test]
fn l11_all_six_actions_no_workspace_temp_unregistered_and_recovery() -> TestResult {
    for case in CASES {
        for reason in [
            SaveSkip::NoWorkspace,
            SaveSkip::TemporaryWorkspace,
            SaveSkip::UnregisteredWorkspace,
        ] {
            with_context(|f| check(f, case, reason))?;
        }
    }
    Ok(())
}

pub(super) fn check(f: &mut Fixture, case: Case, reason: SaveSkip) -> TestResult {
    close_fixture::prepare_l7(f)?;
    let hosts = host_capture::capture(f)?;
    configure(f, reason);
    let report = f.apply(case.action(f))?;
    stages::skipped(&report, reason);
    let expected = case.expected(f);
    expected.assert_memory(f);
    expected.assert_documents(f, false)?;
    assert_disk(f, &expected, reason)?;
    assert_eq!(f.error, None);
    case.assert_recent(f);
    host_capture::assert_hosts(f, &hosts)?;
    f.workspace.root = Some("a".into());
    f.workspace.temporary = false;
    stages::success(&f.apply(super::super::GroupLifecycleAction::Close {
        id: "unknown".into(),
    })?);
    expected.assert_all(f)?;
    case.assert_recent(f);
    host_capture::assert_hosts(f, &hosts)
}

fn assert_disk(f: &Fixture, expected: &expected::Expected, reason: SaveSkip) -> TestResult {
    assert_eq!(
        expected::read(&f.path("settings/settings.json"))?,
        expected.settings()
    );
    assert_eq!(fs::read_to_string(&f.global_file)?, literals::GLOBAL);
    assert!(!f.session_path().exists());
    if reason == SaveSkip::UnregisteredWorkspace {
        assert_eq!(
            expected::read(&f.path("settings/workspaces/af63df4c8601f1a5.json"))?,
            expected.session()
        );
    }
    Ok(())
}

fn configure(f: &mut Fixture, reason: SaveSkip) {
    match reason {
        SaveSkip::NoWorkspace => f.workspace.root = None,
        SaveSkip::TemporaryWorkspace => f.workspace.temporary = true,
        SaveSkip::UnregisteredWorkspace => f.workspace.root = Some("b".into()),
        SaveSkip::PriorFailure => {}
    }
}
