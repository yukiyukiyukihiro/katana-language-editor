use super::{TestResult, fixture::Fixture, snapshot::OwnerSnapshot};
use crate::GroupLifecycleAction as Action;
fn rename(name: &str) -> Action {
    Action::Rename {
        id: "g".into(),
        name: name.into(),
    }
}

#[test]
fn queue_changes_only_pending_state_and_consume_applies_once() -> TestResult {
    let mut f = Fixture::new(None, false)?;
    let groups = f.owner.view().groups.groups().to_vec();
    let disk = f.disk()?;
    let epoch = f.epoch()?;
    let projection_revision = f.owner.projection.revision;
    f.unchanged_hosts()?;

    f.owner.queue_group_popup_action(rename("queued"))?;

    assert_eq!(
        f.owner.pending_group_popup_action(),
        Some(&rename("queued"))
    );
    assert_queue_did_not_apply(&f, &groups, &disk, epoch, projection_revision)?;
    assert_queued_rename_applied(&mut f)
}

fn assert_queued_rename_applied(f: &mut Fixture) -> TestResult {
    let operation = f
        .owner
        .apply_pending_group_popup_action()?
        .ok_or("queued action was not applied")?;
    operation.binding_epoch?;
    let report = operation.outcome?;
    assert!(report.attempts.iter().any(|attempt| {
        attempt.stage == crate::SaveStage::V2Write
            && matches!(&attempt.outcome, crate::SaveOutcome::Succeeded)
    }));
    assert_eq!(f.owner.view().groups.groups()[0].name, "queued");
    let v2_path = f
        .owner
        .context
        .store
        .workspace_state_path(f.directory.path())?;
    let v2: serde_json::Value = serde_json::from_slice(&std::fs::read(v2_path)?)?;
    assert_eq!(v2["groups"][0]["name"], "queued");
    assert_eq!(f.owner.pending_group_popup_action(), None);
    let snapshot = OwnerSnapshot::capture(f)?;
    assert!(f.owner.apply_pending_group_popup_action()?.is_none());
    snapshot.unchanged(f)
}

fn assert_queue_did_not_apply(
    f: &Fixture,
    groups: &[crate::TextTabGroup],
    disk: &[(std::path::PathBuf, Vec<u8>)],
    epoch: u64,
    projection_revision: u64,
) -> TestResult {
    assert_eq!(f.owner.view().groups.groups(), groups);
    assert_eq!(f.disk()?, disk);
    assert_eq!(f.epoch()?, epoch);
    assert_eq!(f.owner.projection.revision, projection_revision);
    f.unchanged_hosts()?;
    Ok(())
}

#[test]
fn pending_queue_keeps_existing_priority_and_last_winner() -> TestResult {
    let mut f = Fixture::new(None, false)?;
    f.owner.queue_group_popup_action(rename("loser"))?;
    f.owner.queue_group_popup_action(Action::Recolor {
        id: "g".into(),
        color_hex: "#abcdef".into(),
    })?;
    f.owner.queue_group_popup_action(rename("still loses"))?;
    assert_eq!(
        f.owner.pending_group_popup_action(),
        Some(&Action::Recolor {
            id: "g".into(),
            color_hex: "#abcdef".into()
        })
    );
    assert_recolor_applied(&mut f)
}

fn assert_recolor_applied(f: &mut Fixture) -> TestResult {
    let operation = f
        .owner
        .apply_pending_group_popup_action()?
        .ok_or("selected action missing")?;
    operation.binding_epoch?;
    operation.outcome?;
    let group = f
        .owner
        .view()
        .groups
        .groups()
        .iter()
        .find(|group| group.id == "g")
        .ok_or("group missing")?;
    assert_eq!(group.name, "Group");
    assert_eq!(group.color_hex, "#abcdef");
    f.unchanged_hosts()
}

#[test]
fn empty_queue_and_selector_leave_owner_unchanged() -> TestResult {
    let mut f = Fixture::new(None, false)?;
    let selection = crate::GroupPopupActionSelection::default();
    assert_eq!(selection.selected(), None);
    assert_eq!(selection.into_selected(), None);
    let before = OwnerSnapshot::capture(&f)?;
    assert!(f.owner.apply_pending_group_popup_action()?.is_none());
    before.unchanged(&f)
}

#[test]
fn unsupported_actions_preserve_selector_and_owner_pending_winners() -> TestResult {
    let mut f = Fixture::new(None, false)?;
    let mut selection = crate::GroupPopupActionSelection::default();
    let selector_winner = rename("selector waiting");
    selection.select(selector_winner.clone())?;
    let waiting = rename("waiting");
    f.owner.queue_group_popup_action(waiting.clone())?;
    let queued = OwnerSnapshot::capture(&f)?;
    assert_unsupported_payloads(&mut f, &mut selection, &selector_winner, &waiting)?;
    queued.unchanged(&f)
}

fn assert_unsupported_payloads(
    f: &mut Fixture,
    selection: &mut crate::GroupPopupActionSelection,
    selector_winner: &Action,
    owner_winner: &Action,
) -> TestResult {
    for unsupported in [
        Action::RemoveMember {
            path: f.paths[0].clone(),
        },
        Action::ToggleCollapse { id: "g".into() },
    ] {
        let selector_error = match selection.select(unsupported.clone()) {
            Ok(()) => return Err("selector accepted unsupported action".into()),
            Err(error) => error,
        };
        assert_eq!(selector_error.0, unsupported);
        assert_eq!(selection.selected(), Some(selector_winner));
        let owner_error = match f.owner.queue_group_popup_action(unsupported.clone()) {
            Ok(()) => return Err("unsupported action was accepted".into()),
            Err(error) => error,
        };
        assert_eq!(owner_error.0, unsupported);
        assert_eq!(f.owner.pending_group_popup_action(), Some(owner_winner));
    }
    Ok(())
}

#[test]
fn failed_save_is_reported_and_consumed_without_retry() -> TestResult {
    let mut f = Fixture::new(None, false)?;
    let settings = f.directory.path().join("settings.json");
    std::fs::rename(&settings, f.directory.path().join("settings.backup"))?;
    std::fs::create_dir(&settings)?;
    f.owner
        .queue_group_popup_action(Action::Ungroup { id: "g".into() })?;

    let operation = f
        .owner
        .apply_pending_group_popup_action()?
        .ok_or("queued action was not applied")?;
    operation.binding_epoch?;
    let report = operation.outcome?;
    assert!(report.attempts.iter().any(|attempt| {
        attempt.stage == crate::SaveStage::SettingsWrite
            && matches!(
                &attempt.outcome,
                crate::SaveOutcome::Failed(crate::SaveFailure::Io { .. })
            )
    }));
    assert!(f.owner.view().groups.groups().is_empty());
    assert_eq!(f.owner.pending_group_popup_action(), None);
    let snapshot = OwnerSnapshot::capture(&f)?;
    assert!(f.owner.apply_pending_group_popup_action()?.is_none());
    snapshot.unchanged(&f)
}

#[test]
fn owners_keep_pending_actions_independent() -> TestResult {
    let mut first = Fixture::new(None, false)?;
    let second = Fixture::new(None, false)?;
    first.owner.queue_group_popup_action(rename("first"))?;
    assert_eq!(
        first.owner.pending_group_popup_action(),
        Some(&rename("first"))
    );
    assert_eq!(second.owner.pending_group_popup_action(), None);
    Ok(())
}
