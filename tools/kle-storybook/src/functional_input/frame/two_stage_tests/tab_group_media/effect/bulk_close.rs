use super::{FrameStamp, TestResult};
use kle_storybook_host::{SaveOutcome, SaveStage, WorkspaceBulkClose, WorkspaceReportReceipt};

pub(in super::super) struct BulkCloseFacts {
    pub(in super::super) epoch: u64,
    pub(in super::super) queued_frame: u64,
    pub(in super::super) applied_frame: u64,
}

pub(super) fn facts(
    records: &[(u64, &WorkspaceReportReceipt)],
    scope: WorkspaceBulkClose,
    (queued_stamp, applied_stamp, settled): (&FrameStamp, &FrameStamp, &FrameStamp),
) -> TestResult<BulkCloseFacts> {
    let [(queued_frame, queued), (applied_frame, applied)] = records else {
        return Err(format!("expected one queued and one applied report, got {records:?}").into());
    };
    assert_eq!(*queued_frame, queued_stamp.frame_number());
    assert_eq!(*applied_frame, applied_stamp.frame_number());
    assert!(*queued_frame < *applied_frame && *applied_frame < settled.frame_number());
    assert_eq!(queued.queued_bulk_close_scope(), Some(scope));
    Ok(BulkCloseFacts {
        epoch: accepted_save(applied)?,
        queued_frame: *queued_frame,
        applied_frame: *applied_frame,
    })
}

fn accepted_save(receipt: &WorkspaceReportReceipt) -> TestResult<u64> {
    let applied = receipt
        .bulk_close_outcome()
        .ok_or("missing applied bulk close outcome")?;
    let epoch = *applied
        .binding_epoch
        .as_ref()
        .map_err(|error| error.to_string())?;
    let save = applied
        .outcome
        .persistence
        .as_ref()
        .ok_or("bulk close save missing")?
        .as_ref()
        .map_err(|error| error.to_string())?;
    assert!(!save.has_failed());
    let writes = save
        .attempts
        .iter()
        .filter(|attempt| attempt.stage == SaveStage::V2Write)
        .collect::<Vec<_>>();
    assert!(
        matches!(writes.as_slice(), [attempt] if matches!(attempt.outcome, SaveOutcome::Succeeded))
    );
    Ok(epoch)
}
