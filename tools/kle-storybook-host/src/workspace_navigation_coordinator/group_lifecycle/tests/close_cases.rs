use super::super::GroupLifecycleAction;
use super::expected::Expected;
use super::support::{Fixture, TestResult, group, with_context};
use super::{close_fixture, host_capture, host_setup, stages};
use crate::TextTabGroups;

#[test]
fn l7_dirty_noncontiguous_pins_recent_cap_and_external_hosts() -> TestResult {
    with_context(|f| {
        close_fixture::prepare_l7(f)?;
        let hosts = host_capture::capture(f)?;
        stages::success(&f.apply(GroupLifecycleAction::Close { id: "g".into() })?);
        Expected::new(
            f,
            &[("B", false)],
            Some(0),
            vec![
                group("h", &f.members(&["A", "ghost"])),
                group("oldempty", &[]),
            ],
        )
        .assert_all(f)?;
        assert_eq!(close_fixture::recent(f), close_fixture::after_l7(f));
        host_capture::assert_hosts(f, &hosts)?;
        for saved in hosts {
            host_setup::roundtrip(&saved.host)?;
        }
        Ok(())
    })
}

#[test]
fn l9_close_active_kept_removed_none_and_all() -> TestResult {
    for (members, active, expected_active) in [
        (vec!["A"], "B", Some(0)),
        (vec!["B"], "B", Some(1)),
        (vec!["A"], "none", Some(1)),
        (vec!["A", "B", "C"], "B", None),
    ] {
        with_context(|f| check_close(f, &members, active, expected_active))?;
    }
    Ok(())
}

fn check_close(
    f: &mut Fixture,
    members: &[&str],
    active: &str,
    expected_active: Option<usize>,
) -> TestResult {
    f.open(&["A", "B", "C"])?;
    if active == "none" {
        let mut all = TextTabGroups::new(vec![group("all", &f.members(&["A", "B", "C"]))]);
        all.toggle_collapse("all", &mut f.nav.registry);
    } else {
        f.select(active)?;
    }
    f.groups = TextTabGroups::new(vec![group("g", &f.members(members))]);
    stages::success(&f.apply(GroupLifecycleAction::Close { id: "g".into() })?);
    let tabs = if members.len() == 3 {
        vec![]
    } else if members == ["B"] {
        vec![("A", false), ("C", false)]
    } else {
        vec![("B", false), ("C", false)]
    };
    Expected::new(f, &tabs, expected_active, vec![]).assert_all(f)?;
    let expected = members
        .iter()
        .map(|n| (f.path(n), false))
        .collect::<Vec<_>>();
    assert_eq!(close_fixture::recent(f), expected);
    Ok(())
}

#[test]
fn l9_recent_keeps_existing_same_path_tuple_without_deduplication() -> TestResult {
    with_context(|f| {
        close_fixture::seed_recent(f)?;
        f.open(&["q4"])?;
        f.groups = TextTabGroups::new(vec![group("g", &f.members(&["q4"]))]);
        stages::success(&f.apply(GroupLifecycleAction::Close { id: "g".into() })?);
        Expected::new(f, &[], None, vec![]).assert_all(f)?;
        let mut expected = close_fixture::before_l7(f);
        expected.push((f.path("q4"), false));
        assert_eq!(close_fixture::recent(f), expected);
        Ok(())
    })
}
