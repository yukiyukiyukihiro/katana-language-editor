use super::super::GroupLifecycleAction;
use super::expected::Expected;
use super::stages;
use super::support::{TestResult, group, run, with_context};
use crate::TextTabGroups;

#[test]
fn l5_unknown_collapse_is_saved() -> TestResult {
    run(
        GroupLifecycleAction::ToggleCollapse {
            id: "unknown".into(),
        },
        vec![group("g", &[]), group("g", &[])],
    )
}

#[test]
fn l5_first_collapse_moves_active_and_expand_does_not_restore() -> TestResult {
    with_context(|f| {
        f.open(&["A", "B", "C"])?;
        f.select("B")?;
        let mut first = group("g", &f.members(&["A", "B"]));
        let mut second = group("g", &f.members(&["C"]));
        second.name = "SECOND".into();
        f.groups = TextTabGroups::new(vec![first.clone(), second.clone()]);
        for collapsed in [true, false, true] {
            stages::success(&f.apply(GroupLifecycleAction::ToggleCollapse { id: "g".into() })?);
            first.collapsed = collapsed;
            Expected::new(
                f,
                &[("A", false), ("B", false), ("C", false)],
                Some(2),
                vec![first.clone(), second.clone()],
            )
            .assert_all(f)?;
        }
        Ok(())
    })
}

#[test]
fn l6_empty_collapse_is_saved() -> TestResult {
    let mut first = group("g", &[]);
    first.collapsed = true;
    run(
        GroupLifecycleAction::ToggleCollapse { id: "g".into() },
        vec![first, group("g", &[])],
    )
}

#[test]
fn l6_all_members_collapse_none_and_expand_remains_none() -> TestResult {
    with_context(|f| {
        f.open(&["A", "B"])?;
        let mut all = group("g", &f.members(&["A", "B"]));
        f.groups = TextTabGroups::new(vec![all.clone()]);
        for collapsed in [true, false] {
            stages::success(&f.apply(GroupLifecycleAction::ToggleCollapse { id: "g".into() })?);
            all.collapsed = collapsed;
            Expected::new(f, &[("A", false), ("B", false)], None, vec![all.clone()])
                .assert_all(f)?;
        }
        f.groups = TextTabGroups::new(vec![group("g", &f.members(&["A"]))]);
        stages::success(&f.apply(GroupLifecycleAction::ToggleCollapse { id: "g".into() })?);
        let mut first = group("g", &f.members(&["A"]));
        first.collapsed = true;
        Expected::new(f, &[("A", false), ("B", false)], Some(1), vec![first]).assert_all(f)
    })
}

#[test]
fn l7_close_empty_first_group_saves_without_document_changes() -> TestResult {
    run(GroupLifecycleAction::Close { id: "g".into() }, vec![])
}

#[test]
fn l8_close_empty_first_group_removes_duplicate_ids() -> TestResult {
    for first_empty in [true, false] {
        with_context(|f| {
            f.open(&["A", "B", "C"])?;
            f.select("B")?;
            let first = group("g", &f.members(if first_empty { &[] } else { &["A"] }));
            let second = group("g", &f.members(if first_empty { &["A"] } else { &["B"] }));
            let h = group("h", &f.members(&["B"]));
            f.groups = TextTabGroups::new(vec![first, second, h.clone()]);
            stages::success(&f.apply(GroupLifecycleAction::Close { id: "g".into() })?);
            let tabs = if first_empty {
                vec![("A", false), ("B", false), ("C", false)]
            } else {
                vec![("B", false), ("C", false)]
            };
            Expected::new(f, &tabs, Some(usize::from(first_empty)), vec![h]).assert_all(f)?;
            let expected = if first_empty {
                vec![]
            } else {
                vec![(f.path("A"), false)]
            };
            assert_eq!(super::close_fixture::recent(f), expected);
            Ok(())
        })?;
    }
    Ok(())
}
