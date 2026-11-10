use super::*;
use assertions::{assert_rejection, assert_unchanged};
use katana_ui_core::egui::text_command_surface::{TabStripGroupTarget, TabStripProposalPortError};

#[path = "group_operations/palette.rs"]
mod palette;

#[path = "group_operations/reports.rs"]
mod reports;

#[path = "group_operations/demo.rs"]
mod demo;

#[test]
fn ungroup_keeps_documents_and_persists_group_removal() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let before = case.snapshot()?;
    case.accepted(
        1,
        TabStripProposalOperation::Ungroup(case.groups[0].clone()),
    )?;
    case.advance_workspace_update()?;

    assert!(case.owner.borrow().view().groups.groups().is_empty());
    assert_eq!(
        case.owner.borrow().view().documents.len(),
        before.documents.len()
    );
    assert_eq!(
        &case.snapshot()?.files[..case.files.len()],
        &before.files[..case.files.len()]
    );
    assert_eq!(persisted_session(&case)?["groups"], serde_json::json!([]));
    reports::assert_single_group_save(&case)
}

#[test]
fn close_group_forces_dirty_members_closed_and_keeps_document_files() -> TestResult {
    let mut case = Case::new(Some(0), true)?;
    let member_path = case.files[0].clone();
    let member_bytes = std::fs::read(&member_path)?;
    let before_count = case.owner.borrow().view().documents.len();
    case.accepted(
        1,
        TabStripProposalOperation::CloseGroup(case.groups[0].clone()),
    )?;
    case.advance_workspace_update()?;

    let owner = case.owner.borrow();
    assert!(owner.view().groups.groups().is_empty());
    assert_eq!(owner.view().documents.len(), before_count - 1);
    assert!(
        owner
            .coordinator
            .registry_for_owner()
            .recently_closed()
            .any(|(path, _)| path == member_path)
    );
    drop(owner);
    assert_eq!(std::fs::read(member_path)?, member_bytes);
    assert_eq!(persisted_session(&case)?["groups"], serde_json::json!([]));
    reports::assert_close_report(&case)
}

#[test]
fn accepted_group_operation_retains_failed_save_attempt_in_typed_report() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let root = case.files[0].parent().ok_or("fixture root missing")?;
    let failed_settings = root.join("failed-settings");
    std::fs::create_dir(&failed_settings)?;
    case.owner.borrow_mut().context.store =
        crate::AppGroupStore::new(failed_settings, root.join("global.json"));
    case.accepted(
        1,
        TabStripProposalOperation::Ungroup(case.groups[0].clone()),
    )?;
    case.advance_workspace_update()?;
    reports::assert_failed_save(&case)
}

#[test]
fn missing_group_and_stale_group_targets_are_rejected() -> TestResult {
    let mut missing = Case::new(Some(0), false)?;
    let before = missing.snapshot()?;
    let unknown = TabStripGroupTarget::from_opaque_bytes(b"not-a-group");
    assert_eq!(
        missing.forward(1, TabStripProposalOperation::Ungroup(unknown)),
        Err(TabStripProposalPortError::Rejected)
    );
    assert_rejection(&missing, WorkspaceTabRejection::UnknownTarget);
    assert_unchanged(&missing, &before)?;

    let mut stale = Case::new(Some(0), false)?;
    stale.owner.borrow_mut().context.groups = crate::TextTabGroups::new(Vec::new());
    let before = stale.snapshot()?;
    assert_eq!(
        stale.forward(
            1,
            TabStripProposalOperation::CloseGroup(stale.groups[0].clone())
        ),
        Err(TabStripProposalPortError::Rejected)
    );
    assert_rejection(&stale, WorkspaceTabRejection::UnknownTarget);
    assert_unchanged(&stale, &before)
}

#[test]
fn demo_opening_restriction_does_not_forbid_semantic_popup_operations() -> TestResult {
    demo::demo_opening_restriction_does_not_forbid_semantic_popup_operations()
}

#[test]
fn demo_id_with_non_demo_name_follows_the_offered_popup_source() -> TestResult {
    let mut case = fixture::case_with_group(Some(0), false, "demo", "Ordinary")?;
    case.accepted(
        1,
        TabStripProposalOperation::Ungroup(case.groups[0].clone()),
    )?;
    case.advance_workspace_update()?;
    assert!(case.owner.borrow().view().groups.groups().is_empty());
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Ungroup { id: queued_id }),
        WorkspaceTabOutcome::Group(crate::WorkspaceOperation {
            outcome: Ok(_),
            ..
        })] if queued_id == "demo"
    ));
    Ok(())
}

pub(super) fn persisted_session(case: &Case) -> TestResult<serde_json::Value> {
    let owner = case.owner.borrow();
    let root = owner
        .context
        .workspace
        .root
        .as_deref()
        .ok_or("workspace root missing")?;
    let path = owner.context.store.workspace_state_path(root)?;
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}
