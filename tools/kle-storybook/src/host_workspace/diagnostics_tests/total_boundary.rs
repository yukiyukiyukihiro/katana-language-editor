use super::writer::{Behavior, WriterCase};
use super::{FailureResultExt, TestResult, domain_failure, effects};
use crate::host_types_runtime::host_workspace::diagnostics::{
    DiagnosticSample, PrimaryFailure, WorkspaceDiagnosticConsumer,
};
use kle_storybook_host::{WorkspaceEffectOutcome, WorkspaceRejection};
use std::{cell::Cell, sync::Arc};

#[test]
fn initial_idle_and_empty_success_do_not_write_total_boundary_unit() -> TestResult {
    let case = WriterCase::new(Behavior::Normal)?;
    let mut consumer = WorkspaceDiagnosticConsumer::new(case.writer);
    assert_eq!(consumer.pending_len(), 0);
    assert_eq!(consumer.delivered_count(), 0);
    assert!(consumer.delivered().is_empty());
    assert!(consumer.latest_failure().is_none());
    let calls = Cell::new(0);
    consumer.boundary(Vec::new(), || {
        calls.set(calls.get() + 1);
        Ok(())
    })?;
    consumer.complete(Vec::new(), Ok(()))?;
    assert_eq!(calls.get(), 1);
    assert_eq!(consumer.pending_len(), 0);
    assert_eq!(consumer.delivered_count(), 0);
    assert!(consumer.delivered().is_empty());
    assert!(consumer.latest_failure().is_none());
    assert_eq!(case.counts.writes.get(), 0);
    assert_eq!(case.counts.flushes.get(), 0);
    Ok(())
}

#[test]
fn empty_domain_failure_after_success_keeps_no_stale_boundary_samples_unit() -> TestResult {
    let case = WriterCase::new(Behavior::Normal)?;
    let mut consumer = WorkspaceDiagnosticConsumer::new(case.writer);
    consumer.complete(
        effects(vec![WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::ReadOnly,
        )]),
        Ok(()),
    )?;
    let latest = consumer.latest_failure().ok_or("latest")? as *const _;
    assert_eq!(consumer.delivered_count(), 1);
    assert_eq!(consumer.pending_len(), 0);
    let before = (case.counts.writes.get(), case.counts.flushes.get());
    let first = consumer
        .complete::<()>(Vec::new(), Err(domain_failure()))
        .require_failure("empty domain failure")?;
    assert_empty_domain(&first, latest)?;
    assert_terminal_without_io(&mut consumer, &first)?;
    assert_eq!(
        (case.counts.writes.get(), case.counts.flushes.get()),
        before
    );
    drop(consumer);
    assert!(first.0.boundary.samples.is_empty());
    Ok(())
}

fn assert_empty_domain(
    first: &crate::root_runtime::StorybookRootError,
    latest: *const DiagnosticSample,
) -> TestResult {
    assert!(matches!(first.0.primary, PrimaryFailure::Domain(_)));
    assert!(first.0.boundary.samples.is_empty());
    assert_eq!(first.0.boundary.acked_prefix, 0);
    assert!(first.0.secondary_delivery.is_none());
    let prior = first
        .0
        .prior_latest_operation_failure
        .as_ref()
        .ok_or("prior")?;
    assert_eq!(Arc::as_ptr(prior), latest);
    Ok(())
}

fn assert_terminal_without_io(
    consumer: &mut WorkspaceDiagnosticConsumer,
    first: &crate::root_runtime::StorybookRootError,
) -> TestResult {
    let calls = Cell::new(0);
    let second = consumer
        .boundary(effects(vec![WorkspaceEffectOutcome::Applied]), || {
            calls.set(calls.get() + 1);
            Ok(())
        })
        .require_failure("same terminal")?;
    assert_eq!(calls.get(), 0);
    assert!(Arc::ptr_eq(&first.0, &second.0));
    let third = consumer
        .complete(Vec::new(), Ok(()))
        .require_failure("latched complete")?;
    assert!(Arc::ptr_eq(&first.0, &third.0));
    Ok(())
}
