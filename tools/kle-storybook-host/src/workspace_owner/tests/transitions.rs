use super::{
    TestResult,
    fixture::{C_SLOT, D_SLOT, Fixture},
};
mod expected_groups;
mod mixed_members;
use crate::{
    ActiveDocumentView, DocumentSelectionOutcome, GroupLifecycleAction, InlineRenameDelivery,
    WorkspaceBindingStamp,
};
use expected_groups::{GROUP_ADD, GROUP_FOREGROUND, GROUP_POLL};
use std::fs;

#[test]
fn aba_tracks_each_switch_once_and_reselect_does_not_spend_stamp() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    let stamp = f.owner.binding_stamp()?;
    let disk = f.disk()?;
    assert!(matches!(
        f.foreground(2)?,
        DocumentSelectionOutcome::ReusedText
    ));
    assert_eq!(f.epoch()?, 1);
    assert!(matches!(
        f.foreground(0)?,
        DocumentSelectionOutcome::ReusedText
    ));
    assert_eq!(f.epoch()?, 2);
    assert!(!f.owner.accepts_binding(&stamp)?);
    let current = f.owner.binding_stamp()?;
    f.foreground(0)?;
    assert_eq!(f.epoch()?, 2);
    assert!(f.owner.accepts_binding(&current)?);
    assert!(f.owner.accepts_binding(&current)?);
    assert_eq!(f.disk()?, disk);
    f.unchanged_hosts()
}

#[test]
fn reorder_same_active_host_does_not_bump_epoch_or_replace_either_rc() -> TestResult {
    let mut f = Fixture::new(Some(2), true)?;
    f.expected.slots = &[(1, false, false), (2, false, true), (0, false, true)];
    f.expected.raw = Some(1);
    let stamp = f.owner.binding_stamp()?;
    let result = f.owner.apply_document_reorder(0, 3, None)?;
    result.outcome?.persistence?;
    assert_eq!(result.binding_epoch?, 0);
    assert_eq!(f.owner.view().raw_active_index, Some(1));
    assert!(f.owner.accepts_binding(&stamp)?);
    f.originals[1].same_host(f.owner.coordinator.active_host().ok_or("active host")?)?;
    f.unchanged_hosts()
}

#[test]
fn unloaded_failure_is_not_old_host_and_success_observes_materialization() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    f.expected.slots = &[(0, false, true), (1, false, true), (2, false, true)];
    f.expected.raw = Some(1);
    let stamp = f.owner.binding_stamp()?;
    assert!(matches!(
        f.foreground(1)?,
        DocumentSelectionOutcome::RetainedUnloaded(_)
    ));
    assert_eq!(f.epoch()?, 1);
    assert!(!f.owner.accepts_binding(&stamp)?);
    assert!(f.owner.coordinator.active_host().is_none());
    fs::write(&f.paths[1], "loaded later")?;
    assert!(matches!(
        f.foreground(1)?,
        DocumentSelectionOutcome::ReusedText
    ));
    assert_eq!(f.epoch()?, 2);
    assert_eq!(
        f.owner
            .coordinator
            .active_host()
            .ok_or("host")?
            .state()
            .text,
        "loaded later"
    );
    f.unchanged_hosts()
}

#[test]
fn group_prepare_foreground_and_each_poll_have_separate_boundaries() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    f.expected = GROUP_FOREGROUND;
    let members = vec![f.paths[3].clone(), f.paths[4].clone()];
    let add = f.owner.add_group_and_open("g", members)?;
    add.outcome.save_before_open?;
    assert_eq!(add.binding_epoch?, 1);
    assert_eq!(add.outcome.enqueued, vec![f.paths[4].clone()]);
    GROUP_ADD.check(&f)?;
    let stamp = f.owner.binding_stamp()?;
    verify_polls(&mut f, stamp)
}

#[test]
fn create_group_with_members_opens_first_and_queues_the_rest() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    let members = vec![f.paths[C_SLOT].clone(), f.paths[D_SLOT].clone()];
    let created =
        f.owner
            .create_group_and_open("Created".into(), "#445566".into(), members.clone())?;
    created.outcome.dispatch.save_before_open?;
    assert_eq!(created.outcome.dispatch.to_open, members);
    assert_eq!(
        created.outcome.dispatch.enqueued,
        vec![f.paths[D_SLOT].clone()]
    );
    assert_eq!(created.binding_epoch?, 1);
    GROUP_ADD.check(&f)?;
    verify_created_group(&f, &created.outcome.group_id)?;
    let stamp = f.owner.binding_stamp()?;
    f.expected = GROUP_FOREGROUND;
    verify_polls(&mut f, stamp)
}

fn verify_created_group(f: &Fixture, id: &str) -> TestResult {
    assert_eq!(f.owner.view().groups.groups().len(), 2);
    let group = f
        .owner
        .view()
        .groups
        .groups()
        .last()
        .ok_or("created group")?;
    assert_eq!(group.id, id);
    assert_eq!(group.name, "Created");
    assert_eq!(group.color_hex, "#445566");
    assert_eq!(
        group.members,
        vec![
            f.paths[C_SLOT].to_string_lossy().into_owned(),
            f.paths[D_SLOT].to_string_lossy().into_owned(),
        ]
    );
    Ok(())
}

fn verify_polls(f: &mut Fixture, stamp: WorkspaceBindingStamp) -> TestResult {
    let poll = f.owner.poll_pending_document_open()?;
    assert_eq!(poll.binding_epoch?, 1);
    assert_eq!(poll.outcome.popped, Some(f.paths[4].clone()));
    assert!(poll.outcome.repaint_required);
    GROUP_POLL.check(f)?;
    assert!(f.owner.accepts_binding(&stamp)?);
    assert!(
        !f.owner
            .poll_pending_document_open()?
            .outcome
            .repaint_required
    );
    assert!(matches!(
        f.foreground(4)?,
        DocumentSelectionOutcome::ReusedText
    ));
    assert_eq!(f.epoch()?, 3);
    f.unchanged_hosts()
}

#[test]
fn create_and_collapse_keep_actual_reports_and_observe_active_change() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    f.expected.raw = Some(1);
    let created = f
        .owner
        .create_group_and_open("New".into(), "#ffffff".into(), vec![])?;
    created.outcome.dispatch.save_before_open?;
    assert!(matches!(
        created.outcome.inline_rename,
        InlineRenameDelivery::Undelivered { .. }
    ));
    assert_eq!(created.binding_epoch?, 0);
    let collapse = f
        .owner
        .apply_group_lifecycle(GroupLifecycleAction::ToggleCollapse { id: "g".into() })?;
    collapse.outcome?;
    assert_eq!(collapse.binding_epoch?, 1);
    assert_eq!(
        f.owner.view().active,
        ActiveDocumentView::Unloaded {
            path: f.paths[1].clone()
        }
    );
    f.unchanged_hosts()
}
