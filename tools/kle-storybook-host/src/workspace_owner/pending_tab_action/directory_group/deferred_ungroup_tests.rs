use crate::{
    GroupLifecycleAction, WorkspaceTabOutcome, WorkspaceTabRejection,
    workspace_owner::tests::fixture::Fixture,
};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn ungrouped_queued_add_returns_unknown_target_once_without_mutation() -> TestResult {
    let mut fixture = Fixture::new(Some(0), true)?;
    assert!(
        fixture
            .owner
            .queue_tab_group_add_many("g".into(), vec![fixture.paths[3].clone()])
    );

    let transition = fixture
        .owner
        .apply_group_lifecycle(GroupLifecycleAction::Ungroup { id: "g".into() })?;
    assert!(!transition.outcome?.has_failed());

    let before_documents = fixture.owner.view().documents;
    let before_active = fixture.owner.view().active;
    let before_groups = fixture.owner.view().groups.groups().to_vec();
    let before_history = closed_history(&fixture);
    let before_disk = fixture.disk()?;

    assert_unknown_target(&mut fixture)?;
    assert_eq!(fixture.owner.view().documents, before_documents);
    assert_eq!(fixture.owner.view().active, before_active);
    assert_eq!(fixture.owner.view().groups.groups(), before_groups);
    assert_eq!(closed_history(&fixture), before_history);
    assert_eq!(fixture.disk()?, before_disk);
    assert!(fixture.owner.apply_pending_tab_action()?.is_none());
    Ok(())
}

fn assert_unknown_target(fixture: &mut Fixture) -> TestResult {
    assert!(matches!(
        fixture.owner.apply_pending_tab_action()?,
        Some(WorkspaceTabOutcome::Rejected(
            WorkspaceTabRejection::UnknownTarget
        ))
    ));
    Ok(())
}

fn closed_history(fixture: &Fixture) -> Vec<(std::path::PathBuf, bool)> {
    fixture
        .owner
        .coordinator
        .registry_for_owner()
        .recently_closed()
        .map(|(path, dirty)| (path.to_path_buf(), dirty))
        .collect()
}
