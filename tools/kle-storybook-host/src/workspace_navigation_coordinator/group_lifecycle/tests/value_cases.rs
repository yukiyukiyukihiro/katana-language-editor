use super::super::GroupLifecycleAction;
use super::expected::Expected;
use super::stages;
use super::support::{Fixture, TestResult, group};
use crate::TextTabGroups;

pub(super) fn check(f: &mut Fixture, id: &str, name: &str, color: &str) -> TestResult {
    f.open(&["A", "B"])?;
    let first = group("g", &f.members(&["A"]));
    let second = group("g", &f.members(&["B"]));
    let demo = group("demo", &[]);
    f.groups = TextTabGroups::new(vec![first.clone(), second.clone(), demo.clone()]);
    let mut expected = Expected::new(
        f,
        &[("A", false), ("B", false)],
        Some(1),
        vec![first, second, demo],
    );
    stages::success(&f.apply(GroupLifecycleAction::Rename {
        id: id.into(),
        name: name.into(),
    })?);
    rename_expected(&mut expected, id, name);
    expected.assert_all(f)?;
    stages::success(&f.apply(GroupLifecycleAction::Recolor {
        id: id.into(),
        color_hex: color.into(),
    })?);
    if id == "g" {
        expected.groups[0].color_hex = color.into();
    }
    if id == "demo" {
        expected.groups[2].color_hex = color.into();
    }
    expected.assert_all(f)
}

fn rename_expected(expected: &mut Expected, id: &str, name: &str) {
    if id == "g" {
        expected.groups[0].name = name.into();
    }
    if id == "demo" {
        expected.groups[2].name = name.into();
    }
}

pub(super) fn recolor_first(f: &mut Fixture, mut expected: Expected) -> TestResult {
    stages::success(&f.apply(GroupLifecycleAction::Recolor {
        id: "g".into(),
        color_hex: "not-a-color".into(),
    })?);
    expected.groups[0].color_hex = "not-a-color".into();
    expected.assert_all(f)
}
