#![cfg(test)]

use super::{Scenario, TestResult, apply_toggle, click_header, read_session, session_path};
use crate::TextTabGroups;
use crate::workspace_owner::tests::fixture::Fixture;
use egui::accesskit::Role;
use serde_json::Value;

const RAW_MEMBER_COUNT: usize = 3;
const OUTSIDE_INDEX: usize = 2;
const HIDDEN: &[(&str, Option<Role>)] = &[("a.md", None), ("missing.md", None), ("b.md", None)];
const ACTIVE_FIRST: &[(&str, Option<Role>)] = &[
    ("a.md", Some(Role::Label)),
    ("missing.md", Some(Role::Button)),
    ("b.md", Some(Role::Button)),
];
const NO_ACTIVE: &[(&str, Option<Role>)] = &[
    ("a.md", Some(Role::Button)),
    ("missing.md", Some(Role::Button)),
    ("b.md", Some(Role::Button)),
];

fn all_members_scenario() -> TestResult<Scenario> {
    let mut fixture = Fixture::new(Some(0), false)?;
    let members = fixture.paths[..RAW_MEMBER_COUNT]
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect();
    let mut groups = fixture.owner.context.groups.groups().to_vec();
    groups[0].members = members;
    fixture.owner.context.groups = TextTabGroups::new(groups);
    Scenario::from_fixture(fixture)
}

fn member_bodies(scenario: &Scenario) -> TestResult<Vec<Option<Vec<u8>>>> {
    ["a.md", "missing.md", "b.md"]
        .iter()
        .map(
            |name| match std::fs::read(scenario.path.with_file_name(name)) {
                Ok(bytes) => Ok(Some(bytes)),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(error) => Err(error.into()),
            },
        )
        .collect()
}

#[test]
fn all_members_collapse_and_expand_keeps_no_active_selection_and_ax_body() -> TestResult {
    let mut scenario = all_members_scenario()?;
    let session = session_path(&scenario)?;
    let before_bodies = member_bodies(&scenario)?;
    click_header(&mut scenario, false, ACTIVE_FIRST)?;
    apply_toggle(&mut scenario, true, None, HIDDEN)?;
    let saved = read_session(&session)?;
    assert_eq!(saved["active_path"], Value::Null);
    assert_eq!(
        saved["groups"][0]["members"].as_array().map(Vec::len),
        Some(RAW_MEMBER_COUNT)
    );
    click_header(&mut scenario, true, HIDDEN)?;
    apply_toggle(&mut scenario, false, None, NO_ACTIVE)?;
    assert_eq!(read_session(&session)?["active_path"], Value::Null);
    assert_eq!(member_bodies(&scenario)?, before_bodies);
    Ok(())
}

#[test]
fn collapse_keeps_active_outside_group() -> TestResult {
    let mut scenario = Scenario::from_fixture(Fixture::new(Some(OUTSIDE_INDEX), false)?)?;
    let session = session_path(&scenario)?;
    click_header(&mut scenario, false, &[("a.md", Some(Role::Button))])?;
    apply_toggle(
        &mut scenario,
        true,
        Some(OUTSIDE_INDEX),
        &[("a.md", None), ("b.md", Some(Role::Label))],
    )?;
    assert_eq!(
        read_session(&session)?["active_path"],
        serde_json::to_value(scenario.path.with_file_name("b.md"))?
    );
    Ok(())
}
