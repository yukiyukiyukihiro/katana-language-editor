use super::*;
use katana_ui_core::egui::text_command_surface::{
    TabStripGroupTarget, TabStripProposalPortError, TabStripText,
};

#[path = "rename/support.rs"]
mod support;
use support::offered_case;

#[path = "rename/queued.rs"]
mod queued;

fn rename(case: &mut Case, nonce: u64, name: &str) -> Result<(), TabStripProposalPortError> {
    case.forward(
        nonce,
        TabStripProposalOperation::RenameGroup {
            group: case.groups[0].clone(),
            name: TabStripText::new(name),
        },
    )
}

fn assert_failed_settings_save(case: &mut Case, name: &str) -> TestResult {
    set_failed_settings_store(case)?;
    rename(case, 1, name).map_err(|error| format!("rename: {error:?}"))?;
    case.advance_workspace_update()?;
    assert_eq!(case.owner.borrow().view().groups.groups()[0].name, name);
    assert_eq!(case.owner.borrow().pending_inline_rename_group(), Some("g"));
    assert!(matches!(case.log.drain().as_slice(), [
        WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Rename { id, name: queued_name }),
        WorkspaceTabOutcome::Group(crate::WorkspaceOperation { outcome: Ok(report), .. })
    ] if id == "g" && queued_name == name && report.attempts.iter().any(|attempt| attempt.stage == crate::SaveStage::SettingsWrite
        && matches!(&attempt.outcome, crate::SaveOutcome::Failed(_)))));
    Ok(())
}

fn set_failed_settings_store(case: &mut Case) -> TestResult {
    let root = case.files[0].parent().ok_or("fixture root missing")?;
    let failed_settings = root.join("failed-settings");
    std::fs::create_dir(&failed_settings)?;
    case.owner.borrow_mut().context.store =
        crate::AppGroupStore::new(failed_settings, root.join("global.json"));
    Ok(())
}

#[test]
fn explicitly_nonoffered_group_rejects_rename_without_effects() -> TestResult {
    let mut case = offered_case("demo", false)?;
    let before = case.snapshot()?;
    assert_eq!(
        rename(&mut case, 1, "demo"),
        Err(TabStripProposalPortError::Rejected)
    );
    assertions::assert_rejection(&case, WorkspaceTabRejection::OperationNotOffered);
    assertions::assert_unchanged(&case, &before)
}

#[test]
fn explicitly_offered_group_can_rename_through_demo_japanese_and_empty_names() -> TestResult {
    let mut case = offered_case("Group", true)?;
    for (nonce, name) in [(1, "demo"), (2, "日本語⭐️"), (3, "")] {
        let before = fixture::persisted_files(&case)?;
        rename(&mut case, nonce, name).map_err(|error| format!("rename: {error:?}"))?;
        case.advance_workspace_update()?;
        assert_eq!(case.owner.borrow().view().groups.groups()[0].name, name);
        assert_eq!(case.owner.borrow().pending_inline_rename_group(), Some("g"));
        assert_eq!(
            &before[..case.files.len()],
            &fixture::persisted_files(&case)?[..case.files.len()]
        );
        assert_eq!(
            super::group_operations::persisted_session(&case)?["groups"][0]["name"],
            name
        );
        support::assert_rename_records(&case.log.drain(), name)?;
    }
    Ok(())
}

#[test]
fn same_name_still_runs_group_save() -> TestResult {
    for failed in [false, true] {
        let mut case = offered_case("Group", true)?;
        if failed {
            set_failed_settings_store(&mut case)?;
        }
        let operation =
            case.owner
                .borrow_mut()
                .apply_group_lifecycle(crate::GroupLifecycleAction::Rename {
                    id: "g".into(),
                    name: "Group".into(),
                })?;
        operation.binding_epoch?;
        let report = operation.outcome?;
        assert!(!report.attempts.is_empty());
        assert_eq!(report.has_failed(), failed);
        assert_eq!(case.owner.borrow().view().groups.groups()[0].name, "Group");
        assert_eq!(case.owner.borrow().pending_inline_rename_group(), Some("g"));
    }
    Ok(())
}

#[test]
fn same_name_popup_notification_does_not_save_or_change_owner() -> TestResult {
    for name in ["Group", "demo", "日本語⭐️", ""] {
        let mut case = offered_case(name, true)?;
        set_failed_settings_store(&mut case)?;
        let before = case.snapshot()?;
        rename(&mut case, 1, name).map_err(|error| format!("rename: {error:?}"))?;
        assert!(matches!(
            case.log.drain().as_slice(),
            [WorkspaceTabOutcome::Unchanged]
        ));
        assertions::assert_unchanged(&case, &before)?;
    }
    Ok(())
}

#[test]
fn rename_retains_failed_settings_save_attempt() -> TestResult {
    assert_failed_settings_save(&mut offered_case("Group", true)?, "Renamed")
}

#[test]
fn unknown_target_is_rejected_without_changes() -> TestResult {
    let mut unknown = offered_case("Group", true)?;
    let before = unknown.snapshot()?;
    let target = TabStripGroupTarget::from_opaque_bytes(b"unknown");
    assert_eq!(
        unknown.forward(
            1,
            TabStripProposalOperation::RenameGroup {
                group: target,
                name: TabStripText::new("x"),
            }
        ),
        Err(TabStripProposalPortError::Rejected)
    );
    assertions::assert_rejection(&unknown, WorkspaceTabRejection::UnknownTarget);
    assertions::assert_unchanged(&unknown, &before)
}

#[test]
fn removed_target_is_rejected_without_changes() -> TestResult {
    let mut missing = offered_case("Group", true)?;
    missing.owner.borrow_mut().context.groups = crate::TextTabGroups::new(Vec::new());
    let before = missing.snapshot()?;
    assert_eq!(
        rename(&mut missing, 1, "x"),
        Err(TabStripProposalPortError::Rejected)
    );
    assertions::assert_rejection(&missing, WorkspaceTabRejection::UnknownTarget);
    assertions::assert_unchanged(&missing, &before)
}

#[test]
fn old_revision_is_rejected_without_changes() -> TestResult {
    let mut stale = offered_case("Group", true)?;
    stale.owner.borrow_mut().projection.revision += 1;
    let before = stale.snapshot()?;
    assert_eq!(
        rename(&mut stale, 1, "x"),
        Err(TabStripProposalPortError::Rejected)
    );
    assertions::assert_rejection(&stale, WorkspaceTabRejection::OldProjection);
    assertions::assert_unchanged(&stale, &before)
}
