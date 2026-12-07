use super::{FrameStamp, TestResult, successful_session_writes};
use kle_storybook_host::{TabReorderReceipt, TextReorderOutcome, WorkspaceReportReceipt};

pub(super) fn facts(
    reports: &[(u64, &WorkspaceReportReceipt)],
    (queued, applied, settled): (&FrameStamp, &FrameStamp, &FrameStamp),
) -> TestResult<(u64, u64, usize)> {
    facts_for(
        reports,
        (queued, applied, settled),
        TextReorderOutcome::SamePositionProcessed,
    )
}

pub(super) fn move_facts(
    reports: &[(u64, &WorkspaceReportReceipt)],
    (queued, applied, settled): (&FrameStamp, &FrameStamp, &FrameStamp),
) -> TestResult<(u64, u64, usize)> {
    facts_for(
        reports,
        (queued, applied, settled),
        TextReorderOutcome::MoveProcessed,
    )
}

fn facts_for(
    reports: &[(u64, &WorkspaceReportReceipt)],
    (queued, applied, settled): (&FrameStamp, &FrameStamp, &FrameStamp),
    expected_outcome: TextReorderOutcome,
) -> TestResult<(u64, u64, usize)> {
    let [
        (start_frame, started),
        (queue_frame, pending),
        (apply_frame, finished),
    ] = reports
    else {
        return Err("expected one drag start, queued reorder and applied reorder".into());
    };
    assert!(matches!(
        started.tab_reorder(),
        Some(TabReorderReceipt::Started)
    ));
    assert!(matches!(
        pending.tab_reorder(),
        Some(TabReorderReceipt::Queued)
    ));
    assert_timing(
        (*start_frame, *queue_frame, *apply_frame),
        (queued, applied, settled),
    );
    let (epoch, writes) = applied_facts(finished, expected_outcome)?;
    Ok((*start_frame, epoch, writes))
}

fn assert_timing(
    (started, queue_frame, apply_frame): (u64, u64, u64),
    (queued, applied, settled): (&FrameStamp, &FrameStamp, &FrameStamp),
) {
    assert_eq!(started.checked_add(1), Some(queue_frame));
    assert_eq!(queue_frame, queued.frame_number);
    assert_eq!(apply_frame, applied.frame_number);
    assert_eq!(
        queued.frame_number.checked_add(1),
        Some(applied.frame_number)
    );
    assert_eq!(
        applied.frame_number.checked_add(1),
        Some(settled.frame_number)
    );
}

fn applied_facts(
    receipt: &WorkspaceReportReceipt,
    expected_outcome: TextReorderOutcome,
) -> TestResult<(u64, usize)> {
    let Some(TabReorderReceipt::Applied(operation)) = receipt.tab_reorder() else {
        return Err("applied reorder report missing".into());
    };
    let epoch = *operation
        .binding_epoch
        .as_ref()
        .map_err(|error| error.to_string())?;
    let report = operation
        .outcome
        .as_ref()
        .map_err(|error| error.to_string())?;
    assert_eq!(report.model_outcome, expected_outcome);
    let save = report
        .persistence
        .as_ref()
        .map_err(|error| error.to_string())?;
    Ok((epoch, successful_session_writes(save)?))
}
