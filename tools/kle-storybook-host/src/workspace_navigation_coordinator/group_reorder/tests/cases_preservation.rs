use super::{
    TestResult, expected::Expected, fixture::with_fixture, host_state, model, runner, stages,
};
use crate::{TextReorderOutcome as Outcome, TextTabGroups, WorkspaceViewMode};
use std::fs;

#[test]
fn j12_move_same_and_skip_preserve_hosts_history_and_navigation_sidecars() -> TestResult {
    for branch in 0..3 {
        run_host_preservation_branch(branch)?;
    }
    Ok(())
}

fn run_host_preservation_branch(branch: usize) -> TestResult {
    with_fixture(|f| {
        prepare_host_preservation(f)?;
        let disk = read_host_files(f)?;
        let (from, to, intent, outcome) = host_preservation_call(branch);
        let expected = host_preservation_expected(f, branch);
        let report = runner::run(f, from, to, intent, outcome)?;
        stages::success(&report.persistence?);
        expected.assert_saved(f)?;
        host_state::assert_live(f)?;
        assert_eq!(read_host_files(f)?, disk);
        host_state::assert_history(f)
    })
}

fn prepare_host_preservation(f: &mut super::fixture::Fixture) -> TestResult {
    f.b0()?;
    host_state::seed(f)?;
    f.nav.set_active_view_mode(WorkspaceViewMode::Split);
    f.nav.set_search_modal_open(true);
    f.nav.scroll_to_line = Some(7);
    Ok(())
}

fn read_host_files(f: &super::fixture::Fixture) -> TestResult<Vec<Vec<u8>>> {
    f.hosts
        .iter()
        .map(|(path, _)| fs::read(path))
        .collect::<Result<Vec<_>, _>>()
        .map_err(Into::into)
}

fn host_preservation_call(branch: usize) -> (usize, usize, Option<Option<String>>, Outcome) {
    match branch {
        0 => (1, 3, None, Outcome::MoveProcessed),
        1 => (1, 1, Some(None), Outcome::SamePositionProcessed),
        _ => (3, 0, None, Outcome::InvalidDifferentPositionSkipped),
    }
}

fn host_preservation_expected(f: &super::fixture::Fixture, branch: usize) -> Expected {
    match branch {
        0 => model::moved(f),
        1 => model::same(f, false, false),
        _ => model::skipped(f),
    }
}

#[test]
fn j12_deleted_and_externally_changed_loaded_files_are_not_reopened_or_saved() -> TestResult {
    for same in [false, true] {
        run_external_file_preservation_case(same)?;
    }
    Ok(())
}

fn run_external_file_preservation_case(same: bool) -> TestResult {
    with_fixture(|f| {
        prepare_external_file_case(f)?;
        let expected = if same {
            model::same(f, false, false)
        } else {
            model::moved(f)
        };
        let report = runner::run(
            f,
            1,
            if same { 1 } else { 3 },
            if same { Some(None) } else { None },
            if same {
                Outcome::SamePositionProcessed
            } else {
                Outcome::MoveProcessed
            },
        )?;
        stages::success(&report.persistence?);
        expected.assert_saved(f)?;
        assert_external_files_preserved(f)?;
        host_state::assert_live(f)?;
        host_state::assert_history(f)
    })
}

fn prepare_external_file_case(f: &mut super::fixture::Fixture) -> TestResult {
    f.b0()?;
    host_state::seed(f)?;
    fs::remove_file(f.path("A"))?;
    fs::write(f.path("B"), b"external replacement\n")?;
    Ok(())
}

fn assert_external_files_preserved(f: &super::fixture::Fixture) -> TestResult {
    assert!(!f.path("A").exists());
    assert_eq!(fs::read(f.path("B"))?, b"external replacement\n");
    assert_eq!(fs::read(f.path("C"))?, b"C disk");
    Ok(())
}

#[test]
fn j13_active_none_is_not_repaired_by_reorder_or_persistence() -> TestResult {
    with_fixture(|f| {
        f.b0()?;
        let mut setup = TextTabGroups::new(vec![model::group(f, "g", &["A", "B", "C"])]);
        setup.toggle_collapse("g", &mut f.nav.registry);
        assert_eq!(f.nav.active_path(), None);
        let expected = Expected::new(
            f,
            &[("A", false), ("C", false), ("B", false)],
            None,
            None,
            model::cleaned(f),
        );
        let report = runner::run(f, 1, 3, None, Outcome::MoveProcessed)?;
        stages::success(&report.persistence?);
        expected.assert_saved(f)
    })
}
