use super::*;
use assertions::{assert_rejection, assert_unchanged};
use katana_ui_core::egui::text_command_surface::{TabStripProposalPortError, TabStripTabTarget};

#[test]
fn create_group_uses_fixed_defaults_and_keeps_document_bytes() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let mut before = case.snapshot()?;
    let path = case.files[0].to_string_lossy().into_owned();
    before.pending_tab_group_creation = Some(case.files[0].clone());
    assert_queued_creation(&mut case, &before)?;
    case.advance_workspace_update()?;
    let report = take_creation(&case, &case.files[0])?;
    assert_creation(&case, &report, &path)?;
    assert_persisted(&case, &report.group_id, &path)?;
    assert_eq!(case.owner.borrow().view().documents, before.documents);
    assert_eq!(case.owner.borrow().view().active, before.active);
    assert_eq!(
        &fixture::persisted_files(&case)?[..case.files.len()],
        &before.files[..case.files.len()]
    );
    assert!(!report.dispatch.save_before_open?.has_failed());
    Ok(())
}

fn assert_queued_creation(case: &mut Case, before: &Snapshot) -> TestResult {
    let path = case.files[0].clone();
    assert_eq!(before.pending_tab_group_creation, Some(path));
    case.accepted(
        1,
        TabStripProposalOperation::CreateGroup(case.tabs[0].clone()),
    )?;
    assertions::assert_unchanged(case, before)?;
    Ok(())
}

fn take_creation(
    case: &Case,
    expected_path: &std::path::Path,
) -> TestResult<crate::GroupDocumentCreateReport> {
    let mut records = case.log.drain();
    if records.len() != 2 {
        return Err("typed creation report missing".into());
    }
    assert!(
        matches!(records.remove(0), WorkspaceTabOutcome::CreationQueued(path) if path.as_path() == expected_path)
    );
    let Some(WorkspaceTabOutcome::Creation(operation)) = records.pop() else {
        return Err("typed creation report missing".into());
    };
    operation.binding_epoch?;
    Ok(operation.outcome)
}

fn assert_creation(
    case: &Case,
    report: &crate::GroupDocumentCreateReport,
    path: &str,
) -> TestResult {
    let owner = case.owner.borrow();
    let groups = owner.view().groups;
    let group = groups
        .groups()
        .iter()
        .find(|group| group.id == report.group_id)
        .ok_or("created group missing")?;
    assert_eq!(group.name, "");
    assert_eq!(group.color_hex, "#4A90D9");
    assert_eq!(group.members, [path]);
    assert!(!group.collapsed);
    assert_rename_requested(&owner, report);
    assert!(report.dispatch.to_open.is_empty());
    assert!(report.dispatch.first.is_none());
    assert!(report.dispatch.enqueued.is_empty());
    Ok(())
}

fn assert_rename_requested(owner: &WorkspaceAppOwner, report: &crate::GroupDocumentCreateReport) {
    assert_eq!(
        owner.pending_inline_rename_group(),
        Some(report.group_id.as_str())
    );
    assert_eq!(
        report.inline_rename,
        crate::InlineRenameDelivery::Undelivered {
            group_id: report.group_id.clone(),
        }
    );
}

fn assert_persisted(case: &Case, id: &str, path: &str) -> TestResult {
    let persisted = super::group_operations::persisted_session(case)?;
    let saved = persisted["groups"]
        .as_array()
        .ok_or("saved groups missing")?
        .iter()
        .find(|group| group["id"] == id)
        .ok_or("saved group missing")?;
    assert_eq!(saved["name"], "");
    assert_eq!(saved["color_hex"], "#4A90D9");
    assert_eq!(saved["members"], serde_json::json!([path]));
    Ok(())
}

#[test]
fn create_retains_settings_failure_and_inline_rename_request() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let root = case.files[0].parent().ok_or("fixture root missing")?;
    let failed = root.join("failed-settings");
    std::fs::create_dir(&failed)?;
    case.owner.borrow_mut().context.store =
        crate::AppGroupStore::new(failed, root.join("global.json"));
    let path = case.files[0].to_string_lossy().into_owned();
    let mut before = case.snapshot()?;
    before.pending_tab_group_creation = Some(case.files[0].clone());
    assert_queued_creation(&mut case, &before)?;
    case.advance_workspace_update()?;
    let report = take_creation(&case, &case.files[0])?;
    assert_creation(&case, &report, &path)?;
    assert!(
        report
            .dispatch
            .save_before_open?
            .attempts
            .iter()
            .any(|attempt| attempt.stage == crate::SaveStage::SettingsWrite
                && matches!(attempt.outcome, crate::SaveOutcome::Failed(_)))
    );
    Ok(())
}

#[test]
fn create_unknown_target_is_rejected_without_writes() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    reject(
        &mut case,
        TabStripTabTarget::from_opaque_bytes(b"unknown"),
        WorkspaceTabRejection::UnknownTarget,
    )
}

#[test]
fn create_currently_pinned_target_is_rejected_without_writes() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let target = case.tabs[2].clone();
    case.owner.borrow_mut().toggle_pin(2)?.binding_epoch?;
    reject(
        &mut case,
        target,
        WorkspaceTabRejection::OperationNotOffered,
    )
}

#[test]
fn create_old_revision_is_rejected_without_writes() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let target = case.tabs[0].clone();
    case.owner.borrow_mut().projection.revision += 1;
    reject(&mut case, target, WorkspaceTabRejection::OldProjection)
}

fn reject(
    case: &mut Case,
    target: TabStripTabTarget,
    expected: WorkspaceTabRejection,
) -> TestResult {
    let before = case.snapshot()?;
    assert_eq!(
        case.forward(1, TabStripProposalOperation::CreateGroup(target)),
        Err(TabStripProposalPortError::Rejected)
    );
    assert_rejection(case, expected);
    assert_unchanged(case, &before)
}
