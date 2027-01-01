use super::FailureResultExt;
use super::writer::{Behavior, SHORT_WRITE_BYTES, WriterCase};
use super::{TestResult, bootstrap_and};
use crate::host_types_runtime::host_workspace::diagnostics::{
    DeliveryPhase, WorkspaceDiagnosticConsumer,
};
use kle_storybook_host::WorkspaceEffectOutcome;

#[test]
fn normal_short_and_interrupted_writes_finish_before_ack_writer_unit() -> TestResult {
    for behavior in [Behavior::Normal, Behavior::Short, Behavior::Interrupted] {
        let case = WriterCase::new(behavior)?;
        let mut consumer = WorkspaceDiagnosticConsumer::new(case.writer);
        consumer.complete(bootstrap_and(Vec::new()), Ok(()))?;
        assert_eq!(consumer.delivered_count(), 1);
        assert_eq!(case.counts.flushes.get(), 1);
        assert_complete_bytes(&case.directory)?;
        if !matches!(behavior, Behavior::Normal) {
            assert!(case.counts.writes.get() > 1);
        }
    }
    Ok(())
}

fn assert_complete_bytes(directory: &tempfile::TempDir) -> TestResult {
    let mut records = bootstrap_and(Vec::new());
    let sample = super::super::DiagnosticSample::new(records.remove(0));
    assert_eq!(
        std::fs::read(directory.path().join("sink.log"))?,
        format!("{sample:?}\n").as_bytes()
    );
    Ok(())
}

#[test]
fn zero_prefix_error_and_flush_error_never_ack_or_retry_writer_unit() -> TestResult {
    for behavior in [Behavior::Zero, Behavior::PrefixError, Behavior::FlushError] {
        let case = WriterCase::new(behavior)?;
        let mut consumer = WorkspaceDiagnosticConsumer::new(case.writer);
        let error = consumer
            .complete(bootstrap_and(Vec::new()), Ok(()))
            .require_failure("delivery refused")?;
        assert_eq!(error.0.boundary.acked_prefix, 0);
        assert_delivery_phase(&error, behavior)?;
        let before = (case.counts.writes.get(), case.counts.flushes.get());
        assert!(consumer.complete(Vec::new(), Ok(())).is_err());
        assert_eq!(
            (case.counts.writes.get(), case.counts.flushes.get()),
            before
        );
        if matches!(behavior, Behavior::PrefixError) {
            assert_eq!(
                std::fs::read(case.directory.path().join("sink.log"))?.len(),
                SHORT_WRITE_BYTES
            );
        }
    }
    Ok(())
}

fn assert_delivery_phase(
    error: &crate::root_runtime::StorybookRootError,
    behavior: Behavior,
) -> TestResult {
    let expected = if matches!(behavior, Behavior::FlushError) {
        DeliveryPhase::Flush
    } else {
        DeliveryPhase::Write
    };
    assert_eq!(error.0.delivery().ok_or("delivery")?.phase, expected);
    let source = &error.0.delivery().ok_or("delivery")?.source;
    if matches!(behavior, Behavior::Zero) {
        assert_eq!(source.kind(), std::io::ErrorKind::WriteZero);
    } else {
        assert!(source.raw_os_error().is_some());
    }
    Ok(())
}

#[test]
fn first_ack_is_preserved_when_next_write_fails_writer_unit() -> TestResult {
    let case = WriterCase::new(Behavior::AfterFirstAck)?;
    let mut consumer = WorkspaceDiagnosticConsumer::new(case.writer);
    let error = consumer
        .complete(bootstrap_and(vec![WorkspaceEffectOutcome::Applied]), Ok(()))
        .require_failure("second write")?;
    assert_eq!(error.0.boundary.acked_prefix, 1);
    assert_eq!(error.0.boundary.samples.len(), 2);
    assert_eq!(case.counts.flushes.get(), 1);
    Ok(())
}
