use super::*;
use common::{assert_failed_save_report, assert_membership_report, raw_target};

#[test]
fn adding_ungrouped_raw_tab_preserves_documents_and_typed_open_report() -> TestResult {
    assert_successful_add()
}

fn assert_successful_add() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let mut before = case.snapshot()?;
    assert_eq!(before.raw_active, Some(0));
    assert!(
        before.groups[0]
            .members
            .iter()
            .all(|path| path != &case.files[2].to_string_lossy())
    );
    before.pending_tab_group_add = Some(("g".into(), case.files[2].clone()));
    add_raw_two(&mut case)?;
    assertions::assert_unchanged(&case, &before)?;
    case.advance_workspace_update()?;
    assert_added_b_to_group(&case, &before.documents)?;
    assert_membership_report(&case)
}

fn add_raw_two(case: &mut Case) -> TestResult {
    let tab = raw_target(case, 2)?;
    let group = case.groups[0].clone();
    case.accepted(1, TabStripProposalOperation::MoveTabToGroup { tab, group })
}

#[test]
fn stale_membership_add_does_not_touch_reopened_tab() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    add_raw_two(&mut case)?;
    {
        let mut owner = case.owner.borrow_mut();
        owner.force_close_document(2)?.binding_epoch?;
        owner
            .select_document(&case.files[2], crate::SelectionIntent::Foreground)?
            .binding_epoch?;
    }
    let mut before = case.snapshot()?;
    before.pending_tab_group_add = None;
    case.advance_workspace_update()?;
    assert!(matches!(
        case.log.drain().as_slice(),
        [
            WorkspaceTabOutcome::MembershipQueued { .. },
            WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::UnknownTarget)
        ]
    ));
    assertions::assert_unchanged(&case, &before)
}

fn assert_added_b_to_group(case: &Case, documents: &[crate::WorkspaceDocumentView]) -> TestResult {
    let after = case.snapshot()?;
    assert_eq!(after.documents, documents);
    for file in [&case.files[0], &case.files[2]] {
        assert!(
            after.groups[0]
                .members
                .iter()
                .any(|path| path == &file.to_string_lossy())
        );
    }
    Ok(())
}

#[test]
fn add_membership_retains_failed_settings_save_report_after_model_change() -> TestResult {
    assert_failed_save_is_retained()
}

fn assert_failed_save_is_retained() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    force_settings_write_failure(&mut case)?;
    let mut before = case.snapshot()?;
    before.pending_tab_group_add = Some(("g".into(), case.files[2].clone()));
    add_raw_two(&mut case)?;
    assertions::assert_unchanged(&case, &before)?;
    case.advance_workspace_update()?;
    assert!(
        case.owner.borrow().view().groups.groups()[0]
            .members
            .iter()
            .any(|path| path == &case.files[2].to_string_lossy())
    );
    assert_failed_save_report(&case)
}

fn force_settings_write_failure(case: &mut Case) -> TestResult {
    let root = case.files[0].parent().ok_or("fixture root missing")?;
    let child = root.join("failed-settings");
    std::fs::create_dir(&child)?;
    case.owner.borrow_mut().context.store =
        crate::AppGroupStore::new(child, root.join("global.json"));
    Ok(())
}
