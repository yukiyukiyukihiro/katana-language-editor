use super::action_cases::{CASES, Case};
use super::collision_paths::{TARGETS, Target};
use super::support::{Fixture, TestResult, with_context};
use super::{close_fixture, collision_report, expected, host_capture, stages};

#[test]
fn l10_all_six_actions_settings_global_v2_write_failures_recover() -> TestResult {
    for case in CASES {
        for target in TARGETS {
            with_context(|f| check(f, case, target, false))?;
        }
    }
    Ok(())
}

#[test]
fn l10_all_six_actions_settings_global_v2_mkdir_failures_recover() -> TestResult {
    for case in CASES {
        for target in TARGETS {
            with_context(|f| check(f, case, target, true))?;
        }
    }
    Ok(())
}

pub(super) fn check(f: &mut Fixture, case: Case, target: Target, mkdir: bool) -> TestResult {
    close_fixture::prepare_l7(f)?;
    let hosts = host_capture::capture(f)?;
    target.collide(f, mkdir)?;
    let report = f.apply(case.action(f))?;
    collision_report::assert_report(&report, target, mkdir);
    collision_report::settings_error(&report, &f.error);
    target.assert_blocked(f, mkdir)?;
    let expected = case.expected(f);
    expected.assert_memory(f);
    expected.assert_documents(f, true)?;
    assert_disk(f, &expected, target, mkdir)?;
    case.assert_recent(f);
    host_capture::assert_hosts(f, &hosts)?;
    assert_eq!(f.error.is_some(), target == Target::Settings);
    let error = f.error.clone();
    target.recover(f, mkdir)?;
    assert_eq!(f.error, error);
    stages::success(&f.apply(super::super::GroupLifecycleAction::Rename {
        id: "unknown".into(),
        name: "no-op recovery".into(),
    })?);
    expected.assert_all(f)?;
    case.assert_recent(f);
    host_capture::assert_hosts(f, &hosts)
}

fn assert_disk(
    f: &Fixture,
    expected: &expected::Expected,
    target: Target,
    mkdir: bool,
) -> TestResult {
    if target != Target::Settings {
        assert_eq!(
            expected::read(&f.path("settings/settings.json"))?,
            expected.settings()
        );
    }
    if target != Target::Global {
        assert_eq!(expected::read(&f.global_file)?, expected::global(true)?);
    }
    if target != Target::V2 && !(target == Target::Settings && mkdir) {
        assert_eq!(expected::read(&f.session_path())?, expected.session());
    }
    Ok(())
}
