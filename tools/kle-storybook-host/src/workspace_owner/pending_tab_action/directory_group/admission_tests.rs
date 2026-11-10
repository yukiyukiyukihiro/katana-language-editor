use super::persisted_test_support::{
    assert_created_group, assert_persisted_group, queue_creation_without_mutation,
};
use crate::{
    ActiveDocumentView, GroupLifecycleAction, WorkspaceSearchEntry, WorkspaceTabOutcome,
    WorkspaceTabRejection, workspace_owner::tests::fixture::Fixture,
};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn create_many_does_not_mutate_until_apply_then_opens_in_order() -> TestResult {
    let mut fixture = Fixture::new(Some(0), true)?;
    let members = vec![fixture.paths[3].clone(), fixture.paths[4].clone()];
    let destination = fixture.directory.path().join("Resolved");
    assert!(queue_creation_without_mutation(
        &mut fixture,
        destination,
        members.clone(),
    )?);

    let outcome = fixture
        .owner
        .apply_pending_tab_action()?
        .ok_or("pending action")?;
    let WorkspaceTabOutcome::Creation(created) = outcome else {
        return Err("expected group creation".into());
    };
    assert_eq!(
        fixture.owner.pending_inline_rename_group(),
        Some(created.outcome.group_id.as_str())
    );
    created.outcome.dispatch.save_before_open?;
    assert_eq!(created.outcome.dispatch.to_open, members);
    assert_eq!(created.outcome.dispatch.enqueued, members[1..]);
    assert_first_open_and_remaining(&fixture, &members);
    assert_created_group(&fixture, &created.outcome.group_id, &members)
}

fn assert_first_open_and_remaining(fixture: &Fixture, members: &[std::path::PathBuf]) {
    let view = fixture.owner.view();
    assert!(matches!(
        view.active,
        ActiveDocumentView::Text { ref path, .. } if path == &members[0]
    ));
    assert_eq!(view.pending, members[1..]);
}

#[test]
fn add_many_opens_first_and_polls_remaining_member_fifo() -> TestResult {
    let mut fixture = Fixture::new(Some(0), true)?;
    let expected = vec![fixture.paths[4].clone(), fixture.paths[3].clone()];
    let members = directory_members(&expected)?;
    assert!(
        fixture
            .owner
            .queue_tab_group_add_many("g".into(), members.clone())
    );

    let outcome = fixture
        .owner
        .apply_pending_tab_action()?
        .ok_or("pending action")?;
    let WorkspaceTabOutcome::Membership(added) = outcome else {
        return Err("expected group membership".into());
    };
    added.outcome.save_before_open?;
    assert_eq!(added.outcome.to_open, expected);
    assert_eq!(added.outcome.enqueued, expected[1..]);
    assert_first_open_and_remaining(&fixture, &expected);
    let persisted_members = [vec![fixture.paths[0].clone()], expected.clone()].concat();
    assert_persisted_group(&fixture, "g", "Group", "#112233", &persisted_members)?;

    let polled = fixture.owner.poll_pending_document_open()?;
    assert_eq!(polled.outcome.popped, Some(fixture.paths[3].clone()));
    assert!(fixture.owner.view().pending.is_empty());
    Ok(())
}

fn directory_members(paths: &[std::path::PathBuf]) -> TestResult<Vec<std::path::PathBuf>> {
    WorkspaceSearchEntry::Directory(vec![
        WorkspaceSearchEntry::Directory(vec![WorkspaceSearchEntry::File(paths[0].clone())]),
        WorkspaceSearchEntry::File(paths[1].with_extension("txt")),
        WorkspaceSearchEntry::File(paths[1].clone()),
    ])
    .markdown_descendants()
    .ok_or_else(|| "directory members".into())
}

#[test]
fn empty_members_leave_existing_pending_action_untouched() -> TestResult {
    let mut fixture = Fixture::new(Some(0), true)?;
    fixture.owner.queue_tab_selection(fixture.paths[2].clone());
    let pending = fixture
        .owner
        .pending_tab_selection()
        .map(std::path::Path::to_path_buf);

    assert!(
        !fixture
            .owner
            .queue_tab_group_creation_many(fixture.directory.path().to_path_buf(), Vec::new(),)
    );
    assert!(
        !fixture
            .owner
            .queue_tab_group_add_many("g".into(), Vec::new())
    );
    assert_eq!(fixture.owner.pending_tab_selection(), pending.as_deref());
    Ok(())
}

#[test]
fn demo_group_is_rejected_without_replacing_pending_action_or_mutating_state() -> TestResult {
    let mut fixture = Fixture::new(Some(0), true)?;
    let pending_path = fixture.paths[1].clone();
    fixture.owner.queue_tab_selection(pending_path.clone());
    let before_documents = fixture.owner.view().documents;
    let before_active = fixture.owner.view().active;
    let before_groups = fixture.owner.view().groups.groups().to_vec();
    let before_disk = fixture.disk()?;

    assert!(
        !fixture
            .owner
            .queue_tab_group_add_many("demo".into(), vec![fixture.paths[0].clone()])
    );

    assert_eq!(
        fixture.owner.pending_tab_selection(),
        Some(pending_path.as_path())
    );
    assert_eq!(fixture.owner.view().documents, before_documents);
    assert_eq!(fixture.owner.view().active, before_active);
    assert_eq!(fixture.owner.view().groups.groups(), before_groups);
    assert_eq!(fixture.disk()?, before_disk);
    Ok(())
}

#[test]
fn unknown_group_is_rejected_without_replacing_pending_action_or_mutating_state() -> TestResult {
    let mut fixture = Fixture::new(Some(0), true)?;
    let pending_path = fixture.paths[1].clone();
    fixture.owner.queue_tab_selection(pending_path.clone());
    let before_documents = fixture.owner.view().documents;
    let before_active = fixture.owner.view().active;
    let before_groups = fixture.owner.view().groups.groups().to_vec();
    let before_disk = fixture.disk()?;

    assert!(
        !fixture
            .owner
            .queue_tab_group_add_many("unknown".into(), vec![fixture.paths[0].clone()],)
    );

    assert_eq!(
        fixture.owner.pending_tab_selection(),
        Some(pending_path.as_path())
    );
    assert_eq!(fixture.owner.view().documents, before_documents);
    assert_eq!(fixture.owner.view().active, before_active);
    assert_eq!(fixture.owner.view().groups.groups(), before_groups);
    assert_eq!(fixture.disk()?, before_disk);
    Ok(())
}

#[test]
fn group_transition_after_queue_rejects_add_without_side_effects() -> TestResult {
    let mut fixture = Fixture::new(Some(0), true)?;
    let members = vec![fixture.paths[3].clone()];
    assert!(fixture.owner.queue_tab_group_add_many("g".into(), members));

    let transition = fixture
        .owner
        .apply_group_lifecycle(GroupLifecycleAction::Rename {
            id: "g".into(),
            name: "Renamed".into(),
        })?;
    assert!(!transition.outcome?.has_failed());
    let before_documents = fixture.owner.view().documents;
    let before_active = fixture.owner.view().active;
    let before_groups = fixture.owner.view().groups.groups().to_vec();
    let before_disk = fixture.disk()?;

    assert!(matches!(
        fixture.owner.apply_pending_tab_action()?,
        Some(WorkspaceTabOutcome::Rejected(
            WorkspaceTabRejection::QueuedGroupProjectionChanged
        ))
    ));
    assert_eq!(fixture.owner.view().documents, before_documents);
    assert_eq!(fixture.owner.view().active, before_active);
    assert_eq!(fixture.owner.view().groups.groups(), before_groups);
    assert_eq!(fixture.disk()?, before_disk);
    Ok(())
}
