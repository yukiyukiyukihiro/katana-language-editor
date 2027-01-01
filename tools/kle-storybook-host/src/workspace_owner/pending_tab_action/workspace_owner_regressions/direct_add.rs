use super::{
    Fixture, TestResult, WorkspaceTabOutcome, assert_group, assert_opened_without_pending_members,
    queue_without_mutation,
};
use std::{fs, path::Path};

#[test]
fn public_add_unknown_target_prepares_membership_then_saves_and_opens() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let path = fixture.paths[4].clone();
    let bytes = b"# Unknown direct add fixture\n";
    let mut groups = fixture.owner.context.groups.groups().to_vec();
    groups[0].members.push(path.to_string_lossy().into_owned());
    fixture.owner.context.groups = crate::TextTabGroups::new(groups);
    queue_without_mutation(&mut fixture, &path, bytes, |fixture| {
        fixture
            .owner
            .queue_tab_group_add("unknown".into(), path.clone());
    })?;
    apply_direct_add(&mut fixture, Some(&path))?;
    assert_opened_without_pending_members(&fixture, &path);
    assert_eq!(fs::read(&path)?, bytes);
    assert_group(&fixture, "g", "Group", "#112233", &fixture.paths[..1])
}

#[test]
fn public_add_demo_target_removes_membership_and_unpins_before_save() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let path = fixture.paths[0].clone();
    fixture.owner.toggle_pin(0)?.outcome.persistence?;
    let mut groups = fixture.owner.context.groups.groups().to_vec();
    groups[0].members = vec![path.to_string_lossy().into_owned()];
    groups.push(crate::TextTabGroup {
        id: "demo".into(),
        name: "Demo".into(),
        color_hex: "#445566".into(),
        collapsed: false,
        members: vec![],
    });
    fixture.owner.context.groups = crate::TextTabGroups::new(groups);
    assert_pin(&fixture, &path, true);
    fixture
        .owner
        .queue_tab_group_add("demo".into(), path.clone());
    apply_direct_add(&mut fixture, None)?;
    assert_pin(&fixture, &path, false);
    assert_group(&fixture, "g", "Group", "#112233", &[])?;
    assert_group(&fixture, "demo", "Demo", "#445566", &[])
}

fn apply_direct_add(fixture: &mut Fixture, expected: Option<&Path>) -> TestResult {
    let outcome = fixture
        .owner
        .apply_pending_tab_action()?
        .ok_or("pending membership")?;
    let WorkspaceTabOutcome::Membership(added) = outcome else {
        return Err("expected direct membership dispatch".into());
    };
    added.outcome.save_before_open?;
    match expected {
        Some(path) => {
            assert_eq!(added.outcome.to_open.len(), 1);
            assert_eq!(added.outcome.to_open[0], path);
        }
        None => assert!(added.outcome.to_open.is_empty()),
    }
    assert!(added.outcome.enqueued.is_empty());
    Ok(())
}

fn assert_pin(fixture: &Fixture, path: &Path, expected: bool) {
    let registry = fixture.owner.coordinator.registry_for_owner();
    assert!((0..registry.open_count()).any(|slot| {
        registry
            .owner_tab_record(slot)
            .is_some_and(|(_, current, pinned)| current == path && pinned == expected)
    }));
}
