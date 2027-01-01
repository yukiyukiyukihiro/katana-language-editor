use super::*;

fn creation(selection: Option<DocumentSelectionOutcome>) -> crate::GroupDocumentCreateReport {
    crate::GroupDocumentCreateReport {
        group_id: "created".into(),
        inline_rename: crate::InlineRenameDelivery::Undelivered {
            group_id: "created".into(),
        },
        dispatch: GroupDocumentAddReport {
            to_open: vec![PathBuf::from("new.md")],
            save_before_open: Ok(WorkspaceSaveReport::default()),
            first: selection.map(|outcome| DocumentSelectionReport {
                outcome,
                append_save: None,
                unavailable: vec![],
            }),
            enqueued: vec![PathBuf::from("next.md")],
        },
    }
}

#[test]
fn creation_keeps_payload_and_undelivered_rename_is_not_success() -> TestResult {
    let receipt =
        WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::Creation(WorkspaceOperation {
            outcome: creation(None),
            binding_epoch: Ok(0),
        }));
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::KnownFailure);
    let WorkspaceTabOutcome::Creation(operation) = &receipt.outcome else {
        return Err("typed creation payload lost".into());
    };
    let report = &operation.outcome;
    assert_eq!(report.group_id, "created");
    assert_eq!(
        report.inline_rename,
        crate::InlineRenameDelivery::Undelivered {
            group_id: "created".into(),
        }
    );
    assert_eq!(report.dispatch.to_open, [PathBuf::from("new.md")]);
    assert_eq!(report.dispatch.enqueued, [PathBuf::from("next.md")]);
    assert!(report.dispatch.save_before_open.is_ok());
    assert!(report.dispatch.first.is_none());
    Ok(())
}

#[test]
fn creation_epoch_and_internal_selection_fault_are_fatal_before_rename() {
    for (epoch, selection) in [
        (Err(WorkspaceOwnerFault::EpochOverflow), None),
        (
            Ok(0),
            Some(DocumentSelectionOutcome::InternalFailure(
                crate::DocumentSelectionError::InvalidSlot { slot: 0, len: 0 },
            )),
        ),
    ] {
        let receipt = WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::Creation(
            WorkspaceOperation {
                outcome: creation(selection),
                binding_epoch: epoch,
            },
        ));
        assert_eq!(receipt.severity(), WorkspaceReportSeverity::Fatal);
    }
}
