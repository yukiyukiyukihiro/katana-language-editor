use super::FailureResultExt;
use super::{BACKLOG_OVER_TAIL, TestResult, consumer, effects};
use kle_storybook_host::{WorkspaceEffectOutcome, WorkspaceRejection};
use std::sync::Arc;

#[test]
fn delivered_tail32_latest1_never_becomes_producer_quota_consumer_unit() -> TestResult {
    let (_directory, mut consumer) = consumer()?;
    consumer.complete(
        effects(vec![WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::ReadOnly,
        )]),
        Ok(()),
    )?;
    let latest = consumer.latest_failure().ok_or("latest")? as *const _;
    for delivered in 1..=BACKLOG_OVER_TAIL {
        consumer.complete(effects(vec![WorkspaceEffectOutcome::Applied]), Ok(()))?;
        assert_eq!(
            consumer.delivered().len(),
            (delivered + 1).min(BACKLOG_OVER_TAIL - 1)
        );
        assert_eq!(consumer.pending_len(), 0);
    }
    assert_eq!(consumer.delivered().len(), BACKLOG_OVER_TAIL - 1);
    assert_eq!(
        consumer.latest_failure().ok_or("latest after eviction")? as *const _,
        latest
    );
    assert_eq!(consumer.delivered_count(), BACKLOG_OVER_TAIL + 1);
    consumer.complete(Vec::new(), Ok(()))?;
    assert_eq!(consumer.delivered_count(), BACKLOG_OVER_TAIL + 1);
    Ok(())
}

#[test]
fn terminal_entry_preserves_first_arc_and_performs_no_operation_consumer_unit() -> TestResult {
    let (_directory, mut consumer) = consumer()?;
    let first = consumer
        .complete::<()>(Vec::new(), Err(super::domain_failure()))
        .require_failure("first")?;
    let calls = std::cell::Cell::new(0);
    let second = consumer
        .boundary(Vec::new(), || {
            calls.set(1);
            Ok(())
        })
        .require_failure("same terminal")?;
    assert_eq!(calls.get(), 0);
    assert!(Arc::ptr_eq(&first.0, &second.0));
    Ok(())
}
