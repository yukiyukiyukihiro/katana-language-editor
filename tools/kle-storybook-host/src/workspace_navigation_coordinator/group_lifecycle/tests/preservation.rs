use super::action_cases::{CASES, Case};
use super::support::{Fixture, TestResult, with_context};
use super::{close_fixture, host_capture, host_setup, stages};
use crate::WorkspaceViewMode;

#[test]
fn l12_all_six_actions_preserve_live_closed_hosts_and_raw_sidecars() -> TestResult {
    for case in CASES {
        with_context(|f| check(f, case))?;
    }
    Ok(())
}

pub(super) fn check(f: &mut Fixture, case: Case) -> TestResult {
    close_fixture::prepare_l7(f)?;
    host_setup::prepare(f)?;
    let sidecars = prepare_sidecars(f)?;
    let hosts = host_capture::capture(f)?;
    stages::success(&f.apply(case.action(f))?);
    case.expected(f).assert_all(f)?;
    case.assert_recent(f);
    assert_eq!(f.nav.view_modes, sidecars);
    assert!(f.nav.search_modal_open());
    assert_eq!(f.nav.scroll_to_line, Some(37));
    let mode = if case == Case::Close || case == Case::Collapse {
        WorkspaceViewMode::CodeOnly
    } else {
        WorkspaceViewMode::Split
    };
    assert_eq!(f.nav.active_view_mode(), mode);
    host_capture::assert_hosts(f, &hosts)?;
    for saved in hosts {
        host_setup::roundtrip(&saved.host)?;
    }
    Ok(())
}

fn prepare_sidecars(f: &mut Fixture) -> TestResult<Vec<(std::path::PathBuf, WorkspaceViewMode)>> {
    for (name, mode) in [
        ("A", WorkspaceViewMode::Split),
        ("B", WorkspaceViewMode::CodeOnly),
        ("C", WorkspaceViewMode::PreviewOnly),
        ("D", WorkspaceViewMode::Split),
    ] {
        f.select(name)?;
        f.nav.set_active_view_mode(mode);
    }
    f.nav.set_search_modal_open(true);
    f.nav.scroll_to_line = Some(37);
    Ok(f.nav.view_modes.clone())
}
