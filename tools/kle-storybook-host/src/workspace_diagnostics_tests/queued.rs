#![cfg(test)]

use super::{TestResult, WorkspaceReportReceipt, WorkspaceReportSeverity};
use crate::WorkspaceTabOutcome;
use crate::{GroupLifecycleAction as Action, GroupPopupActionSelectionError};

#[test]
fn queued_bulk_close_keeps_its_scope_without_claiming_any_closed_records() -> TestResult {
    let action = crate::WorkspaceBulkClose::Right(3);
    let receipt =
        WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::BulkCloseQueued(action));
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::Observed);
    assert_eq!(receipt.queued_bulk_close_scope(), Some(action));
    assert!(receipt.bulk_close_outcome().is_none());
    Ok(())
}

#[test]
fn queued_close_keeps_record_identity_without_claiming_a_closed_document() -> TestResult {
    let identity = uuid::Uuid::new_v4();
    let receipt = WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::CloseQueued(identity));
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::Observed);
    assert!(receipt.queued_bulk_close_scope().is_none());
    assert!(receipt.bulk_close_outcome().is_none());
    assert!(
        matches!(receipt.outcome, WorkspaceTabOutcome::CloseQueued(record) if record == identity)
    );
    Ok(())
}

#[test]
fn queued_membership_keeps_group_and_raw_path_without_claiming_a_model_change() -> TestResult {
    let path = std::path::PathBuf::from("日本語⭐️.md");
    let receipt = WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::MembershipQueued {
        group: "g".into(),
        path: path.clone(),
    });
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::Observed);
    assert!(
        matches!(&receipt.outcome, WorkspaceTabOutcome::MembershipQueued { group, path: retained }
        if group == "g" && retained == &path)
    );
    let receipt = WorkspaceReportReceipt::from_outcome(
        WorkspaceTabOutcome::MembershipRemovalQueued(path.clone()),
    );
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::Observed);
    assert!(
        matches!(&receipt.outcome, WorkspaceTabOutcome::MembershipRemovalQueued(retained) if retained == &path)
    );
    Ok(())
}

#[test]
fn queued_creation_keeps_initial_member_without_claiming_a_created_group() -> TestResult {
    let path = std::path::PathBuf::from("日本語⭐️.md");
    let receipt =
        WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::CreationQueued(path.clone()));
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::Observed);
    let WorkspaceTabOutcome::CreationQueued(retained) = &receipt.outcome else {
        return Err("creation candidate was reported as applied".into());
    };
    assert_eq!(retained, &path);
    Ok(())
}

#[test]
fn queued_restore_does_not_claim_that_a_history_record_was_restored() -> TestResult {
    let receipt = WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::RestoreQueued);
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::Observed);
    assert!(matches!(
        receipt.outcome,
        WorkspaceTabOutcome::RestoreQueued
    ));
    Ok(())
}

#[test]
fn queued_pin_retains_raw_slot_without_claiming_applied_pin() -> TestResult {
    let receipt = WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::PinQueued(2));
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::Observed);
    assert!(matches!(receipt.outcome, WorkspaceTabOutcome::PinQueued(2)));
    Ok(())
}

#[test]
fn queued_selection_keeps_raw_path_without_claiming_applied_selection() -> TestResult {
    let path = std::path::PathBuf::from("日本語⭐️.md");
    let receipt =
        WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::SelectionQueued(path.clone()));
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::Observed);
    let WorkspaceTabOutcome::SelectionQueued(retained) = &receipt.outcome else {
        return Err("queued selection was reclassified as applied".into());
    };
    assert_eq!(retained, &path);
    Ok(())
}

#[test]
fn queued_candidate_keeps_payload_and_is_distinct_from_an_applied_operation() -> TestResult {
    let action = Action::Rename {
        id: "g".into(),
        name: "pending 日本語⭐️".into(),
    };
    let receipt =
        WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::GroupQueued(action.clone()));
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::Observed);
    let WorkspaceTabOutcome::GroupQueued(retained) = &receipt.outcome else {
        return Err("queued candidate was reclassified as applied".into());
    };
    assert_eq!(retained, &action);
    assert!(format!("{receipt:?}").contains("GroupQueued"));
    Ok(())
}

#[test]
fn queued_toggle_collapse_exposes_only_its_group_key() {
    let receipt = WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::GroupQueued(
        Action::ToggleCollapse {
            id: "group-1".into(),
        },
    ));

    assert_eq!(receipt.queued_collapse_key(), Some("group-1"));
    assert!(receipt.group_save_outcome().is_none());
}

#[test]
fn applied_group_exposes_save_report_and_binding_epoch_without_action_id() -> TestResult {
    let receipt = WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::Group(
        crate::WorkspaceOperation {
            outcome: Ok(crate::WorkspaceSaveReport {
                attempts: vec![crate::SaveAttempt {
                    stage: crate::SaveStage::V2Write,
                    outcome: crate::SaveOutcome::Succeeded,
                }],
            }),
            binding_epoch: Ok(7),
        },
    ));

    let operation = receipt
        .group_save_outcome()
        .ok_or("missing applied group outcome")?;
    assert!(matches!(operation.binding_epoch, Ok(7)));
    let report = operation
        .outcome
        .as_ref()
        .map_err(|error| error.to_string())?;
    assert!(report.attempts.iter().any(|attempt| {
        attempt.stage == crate::SaveStage::V2Write
            && matches!(attempt.outcome, crate::SaveOutcome::Succeeded)
    }));
    assert!(receipt.queued_collapse_key().is_none());
    Ok(())
}

#[test]
fn rejected_queue_candidate_retains_original_error_instead_of_succeeding() -> TestResult {
    let action = Action::ToggleCollapse {
        id: "unsupported".into(),
    };
    let receipt = WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::GroupQueueRejected(
        GroupPopupActionSelectionError(action.clone()),
    ));
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::KnownFailure);
    let WorkspaceTabOutcome::GroupQueueRejected(retained) = &receipt.outcome else {
        return Err("queue rejection payload lost".into());
    };
    assert_eq!(retained.0, action);
    Ok(())
}
