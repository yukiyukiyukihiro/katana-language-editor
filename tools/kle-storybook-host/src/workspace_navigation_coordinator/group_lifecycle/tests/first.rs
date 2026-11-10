use super::super::GroupLifecycleAction;
use super::expected::Expected;
use super::stages;
use super::support::{TestResult, group, run, with_context};
use crate::TextTabGroups;

#[test]
fn l1_first_match_rename_and_recolor_keep_second_group() -> TestResult {
    with_context(|f| {
        f.open(&["A", "B", "C"])?;
        f.select("B")?;
        let mut first = group("g", &f.members(&["A"]));
        first.name = "N".into();
        first.color_hex = "raw".into();
        let mut second = group("g", &f.members(&["B"]));
        second.name = "SECOND".into();
        let empty = group("h", &[]);
        f.groups = TextTabGroups::new(vec![first.clone(), second.clone(), empty.clone()]);
        let report = f.apply(GroupLifecycleAction::Rename {
            id: "g".into(),
            name: " ".into(),
        })?;
        first.name = " ".into();
        stages::success(&report);
        let expected = Expected::new(
            f,
            &[("A", false), ("B", false), ("C", false)],
            Some(1),
            vec![first.clone(), second.clone(), empty.clone()],
        );
        expected.assert_all(f)?;
        super::value_cases::recolor_first(f, expected)
    })
}

#[test]
fn l2_unknown_rename_still_saves() -> TestResult {
    run(
        GroupLifecycleAction::Rename {
            id: "unknown".into(),
            name: "x".into(),
        },
        vec![group("g", &[]), group("g", &[])],
    )
}

#[test]
fn l2_same_unknown_empty_and_demo_values_still_save() -> TestResult {
    for id in ["g", "unknown", "demo"] {
        for (name, color) in [("g", "#112233"), ("", "not-a-color")] {
            with_context(|f| super::value_cases::check(f, id, name, color))?;
        }
    }
    Ok(())
}

#[test]
fn l3_ungroup_removes_all_matching_ids() -> TestResult {
    with_context(|f| {
        f.open(&["A", "B", "C"])?;
        f.select("B")?;
        let empty = group("h", &[]);
        let ghost = group("k", &f.members(&["ghost"]));
        f.groups = TextTabGroups::new(vec![
            group("g", &f.members(&["A"])),
            group("g", &f.members(&["B"])),
            empty.clone(),
            ghost.clone(),
        ]);
        let report = f.apply(GroupLifecycleAction::Ungroup { id: "g".into() })?;
        stages::success(&report);
        Expected::new(
            f,
            &[("A", false), ("B", false), ("C", false)],
            Some(1),
            vec![empty, ghost],
        )
        .assert_all(f)
    })
}

#[test]
fn l3_demo_and_unknown_ungroup_preserve_documents() -> TestResult {
    for id in ["demo", "unknown"] {
        with_context(|f| {
            f.open(&["A"])?;
            f.groups = TextTabGroups::new(vec![group("demo", &f.members(&["A"]))]);
            let expected = if id == "demo" {
                vec![]
            } else {
                vec![group("demo", &f.members(&["A"]))]
            };
            stages::success(&f.apply(GroupLifecycleAction::Ungroup { id: id.into() })?);
            Expected::new(f, &[("A", false)], Some(0), expected).assert_all(f)
        })?;
    }
    Ok(())
}

#[test]
fn l4_remove_member_removes_empty_groups_on_real_filesystem() -> TestResult {
    for name in ["A", "missing"] {
        with_context(|f| {
            f.open(&["A", "B"])?;
            let g = group("g", &f.members(&["A", "A", "B"]));
            let h = group("h", &f.members(&["A"]));
            let k = group("k", &f.members(&["ghost"]));
            f.groups =
                TextTabGroups::new(vec![g.clone(), h.clone(), group("empty", &[]), k.clone()]);
            let expected = if name == "A" {
                vec![group("g", &f.members(&["B"])), k]
            } else {
                vec![g, h, k]
            };
            stages::success(&f.apply(GroupLifecycleAction::RemoveMember { path: f.path(name) })?);
            Expected::new(f, &[("A", false), ("B", false)], Some(1), expected).assert_all(f)
        })?;
    }
    Ok(())
}
