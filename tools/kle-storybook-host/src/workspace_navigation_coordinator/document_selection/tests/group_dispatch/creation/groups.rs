use super::{BFixture, TestResult, helpers, stages, undelivered, with_fixture};
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use crate::{TextTabGroup, TextTabGroups};
use serde_json::json;
use std::path::Path;

#[test]
fn i5_create_prunes_demo_and_empty_removes_all_members_unpins_first_only_keeps_raw_fields()
-> TestResult {
    with_fixture(|f| {
        duplicate_slots(f);
        let before = super::capture::Slots::new(f);
        let report = f.i5_create(
            "  raw name  ",
            "not-a-color",
            vec!["parent/A".into(), "parent/./A".into(), "parent/A".into()],
            true,
        );
        undelivered(&report);
        stages::success(&report.dispatch.save_before_open?);
        assert!(report.dispatch.first.is_none());
        assert!(report.dispatch.to_open.is_empty());
        assert_group_slots(f, &before)?;
        let groups = json!([
            {"id":"old","name":"original","color_hex":"raw-old","collapsed":true,"members":["keep"]},
            {"id":report.group_id,"name":"  raw name  ","color_hex":"not-a-color","collapsed":false,"members":["parent/A","parent/./A","parent/A"]}
        ]);
        assert_eq!(serde_json::to_value(f.groups.groups())?, groups);
        helpers::with_groups(
            f,
            &[("parent/A".into(), false), ("parent/./A".into(), true)],
            Some(1),
            groups,
        )
    })
}

fn assert_group_slots(f: &BFixture, before: &super::capture::Slots) -> TestResult {
    before.check(f, &[0, 1], &[false, true], None)?;
    before.recent_unchanged(f);
    assert_eq!(Records::capture(&f.nav.registry).active, Some(1));
    Ok(())
}

fn duplicate_slots(f: &mut BFixture) {
    assert_eq!(Path::new("parent/A"), Path::new("parent/./A"));
    f.groups = TextTabGroups::new(vec![
        group("demo", &["parent/A", "parent/./A"]),
        group("old", &["keep", "parent/A", "parent/A", "parent/./A"]),
        group("empty", &[]),
        group("gone", &["parent/A"]),
    ]);
    Records::push(
        &mut f.nav.registry,
        Path::new("parent/A"),
        true,
        Payload::Unloaded,
    );
    Records::push(
        &mut f.nav.registry,
        Path::new("parent/./A"),
        true,
        Payload::Unloaded,
    );
    Records::active(&mut f.nav.registry, Some(1));
    Records::recent(&mut f.nav.registry, Path::new("recent"), true);
}

fn group(id: &str, members: &[&str]) -> TextTabGroup {
    TextTabGroup {
        id: id.into(),
        name: "original".into(),
        color_hex: "raw-old".into(),
        collapsed: true,
        members: members.iter().map(|s| (*s).into()).collect(),
    }
}

#[test]
fn i5_new_empty_group_survives_while_previous_empty_group_is_removed() -> TestResult {
    with_fixture(|f| {
        let first = f.i5_create("one", "", vec![], false);
        undelivered(&first);
        stages::success(&first.dispatch.save_before_open?);
        let second = f.i5_create("two", "", vec![], false);
        undelivered(&second);
        stages::success(&second.dispatch.save_before_open?);
        let groups = super::initial_groups_plus(&second.group_id, "two", "", &[]);
        assert_eq!(serde_json::to_value(f.groups.groups())?, groups);
        helpers::with_groups(f, &[], None, groups)
    })
}
