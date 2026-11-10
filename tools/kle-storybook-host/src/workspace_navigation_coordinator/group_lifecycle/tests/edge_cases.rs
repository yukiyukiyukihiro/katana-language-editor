use super::super::GroupLifecycleAction;
use super::expected::Expected;
use super::stages;
use super::support::{TestResult, group, with_context};
use crate::TextTabGroups;

#[test]
fn l2_l6_l9_unknown_actions_keep_nonempty_registry_and_save() -> TestResult {
    for action in unknown_actions() {
        with_context(|f| {
            f.open(&["A", "B"])?;
            let g = group("g", &f.members(&["A"]));
            f.groups = TextTabGroups::new(vec![g.clone()]);
            stages::success(&f.apply(action)?);
            Expected::new(f, &[("A", false), ("B", false)], Some(1), vec![g]).assert_all(f)?;
            assert!(super::close_fixture::recent(f).is_empty());
            Ok(())
        })?;
    }
    Ok(())
}

fn unknown_actions() -> [GroupLifecycleAction; 6] {
    [
        GroupLifecycleAction::Rename {
            id: "unknown".into(),
            name: "".into(),
        },
        GroupLifecycleAction::Recolor {
            id: "unknown".into(),
            color_hex: "raw".into(),
        },
        GroupLifecycleAction::Ungroup {
            id: "unknown".into(),
        },
        GroupLifecycleAction::RemoveMember {
            path: "missing".into(),
        },
        GroupLifecycleAction::ToggleCollapse {
            id: "unknown".into(),
        },
        GroupLifecycleAction::Close {
            id: "unknown".into(),
        },
    ]
}

#[test]
fn l6_empty_member_group_with_live_documents_keeps_active() -> TestResult {
    with_context(|f| {
        f.open(&["A", "B"])?;
        f.groups = TextTabGroups::new(vec![group("g", &[])]);
        stages::success(&f.apply(GroupLifecycleAction::ToggleCollapse { id: "g".into() })?);
        let mut expected = group("g", &[]);
        expected.collapsed = true;
        Expected::new(f, &[("A", false), ("B", false)], Some(1), vec![expected]).assert_all(f)
    })
}

#[test]
fn l3_l6_l9_demo_collapse_close_do_not_add_demo_rejection() -> TestResult {
    with_context(|f| {
        f.open(&["A", "B"])?;
        f.select("A")?;
        let mut demo = group("demo", &f.members(&["A"]));
        f.groups = TextTabGroups::new(vec![demo.clone()]);
        stages::success(&f.apply(GroupLifecycleAction::ToggleCollapse { id: "demo".into() })?);
        demo.collapsed = true;
        Expected::new(f, &[("A", false), ("B", false)], Some(1), vec![demo]).assert_all(f)?;
        stages::success(&f.apply(GroupLifecycleAction::Close { id: "demo".into() })?);
        Expected::new(f, &[("B", false)], Some(0), vec![]).assert_all(f)
    })
}

#[test]
fn l9_nonempty_ghost_group_close_on_empty_registry_still_saves() -> TestResult {
    with_context(|f| {
        f.groups = TextTabGroups::new(vec![group("g", &f.members(&["ghost"]))]);
        stages::success(&f.apply(GroupLifecycleAction::Close { id: "g".into() })?);
        Expected::new(f, &[], None, vec![]).assert_all(f)
    })
}

#[test]
fn l4_remove_demo_member_does_not_reject_or_close_document() -> TestResult {
    with_context(|f| {
        f.open(&["A"])?;
        f.groups = TextTabGroups::new(vec![group("demo", &f.members(&["A", "ghost"]))]);
        stages::success(&f.apply(GroupLifecycleAction::RemoveMember { path: f.path("A") })?);
        Expected::new(
            f,
            &[("A", false)],
            Some(0),
            vec![group("demo", &f.members(&["ghost"]))],
        )
        .assert_all(f)
    })
}
