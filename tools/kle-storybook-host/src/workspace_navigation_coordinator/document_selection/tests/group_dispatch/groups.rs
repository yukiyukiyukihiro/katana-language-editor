use super::{TestResult, helpers, stages, with_fixture};
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use crate::{TextTabGroup, TextTabGroups};
use serde_json::json;
use std::path::Path;

fn group(id: &str, name: &str, collapsed: bool, members: &[&str]) -> TextTabGroup {
    TextTabGroup {
        id: id.into(),
        name: name.into(),
        color_hex: "#234567".into(),
        collapsed,
        members: members.iter().map(|s| (*s).into()).collect(),
    }
}

#[test]
fn d01_first_target_full_fields_same_id_empty_kept_other_empty_pruned_first_unpin_only()
-> TestResult {
    with_fixture(|f| {
        f.groups = TextTabGroups::new(vec![
            group("g", "one", true, &["keep", "A", "A"]),
            group("g", "two", false, &["A"]),
            group("other", "three", true, &["A"]),
        ]);
        duplicate_slots(f);
        let add = f.c_add("g", vec!["A".into(), "A".into()], true);
        stages::success(&add.save_before_open?);
        assert!(add.first.is_none());
        assert_first_unpin(f);
        assert_targets(f);
        let groups = json!([
            {"id":"g","name":"one","color_hex":"#234567","collapsed":true,"members":["keep","A","A"]},
            {"id":"g","name":"two","color_hex":"#234567","collapsed":false,"members":[]}
        ]);
        helpers::with_groups(
            f,
            &[("A".into(), false), ("./A".into(), true)],
            Some(1),
            groups,
        )
    })
}

fn assert_targets(f: &super::BFixture) {
    assert_eq!(
        f.groups.groups(),
        &[
            group("g", "one", true, &["keep", "A", "A"]),
            group("g", "two", false, &[]),
        ]
    );
}

#[test]
fn d02_unknown_demo_apply_removal_unpin_no_prune_and_still_open_missing_members() -> TestResult {
    for id in ["unknown", "demo"] {
        with_fixture(|f| {
            f.groups = TextTabGroups::new(vec![
                group("demo", "demo", true, &["A"]),
                group("other", "other", false, &["A"]),
            ]);
            Records::push(&mut f.nav.registry, Path::new("A"), true, Payload::Unloaded);
            let missing = f.path("missing.md");
            let tail = f.path("tail.md");
            let add = f.c_add(id, vec!["A".into(), missing.clone(), tail.clone()], false);
            stages::success(&add.save_before_open?);
            assert!(matches!(
                add.first.ok_or("first")?.outcome,
                super::DocumentSelectionOutcome::ForegroundLoadFailed(_error)
            ));
            assert_eq!(add.enqueued, vec![tail]);
            assert_eq!(f.nav.registry.is_pinned(0), Some(false));
            assert_empty_unpruned(f);
            let groups = json!([
                {"id":"demo","name":"demo","color_hex":"#234567","collapsed":true,"members":[]},
                {"id":"other","name":"other","color_hex":"#234567","collapsed":false,"members":[]}
            ]);
            helpers::with_groups(f, &[("A".into(), false)], None, groups)
        })?;
    }
    Ok(())
}

fn duplicate_slots(f: &mut super::BFixture) {
    Records::push(&mut f.nav.registry, Path::new("A"), true, Payload::Unloaded);
    Records::push(
        &mut f.nav.registry,
        Path::new("./A"),
        true,
        Payload::Unloaded,
    );
    Records::active(&mut f.nav.registry, Some(1));
}

fn assert_first_unpin(f: &super::BFixture) {
    assert_eq!(f.nav.registry.is_pinned(0), Some(false));
    assert_eq!(f.nav.registry.is_pinned(1), Some(true));
    let actual = Records::capture(&f.nav.registry);
    assert_eq!(actual.slots.len(), 2);
    assert_eq!(actual.slots[0].path.as_os_str(), Path::new("A").as_os_str());
    assert_eq!(
        actual.slots[1].path.as_os_str(),
        Path::new("./A").as_os_str()
    );
}

fn assert_empty_unpruned(f: &super::BFixture) {
    assert_eq!(
        f.groups.groups(),
        &[
            group("demo", "demo", true, &[]),
            group("other", "other", false, &[]),
        ]
    );
}
