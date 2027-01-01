use super::FailureResultExt;
use super::writer::{Behavior, WriterCase};
use super::{BACKLOG_OVER_TAIL, TestResult, bootstrap_and, consumer};
use crate::host_types_runtime::host_workspace::diagnostics::{
    DeliveryPhase, DiagnosticRecord, PrimaryFailure, WorkspaceDiagnosticConsumer,
};
use kle_storybook_host::{WorkspaceEffectOutcome, WorkspaceProjectionError};
use std::{cell::Cell, sync::Arc};

#[test]
fn initial_bootstrap_io_failure_owns_b0_b1_b33_before_root_consumer_unit() -> TestResult {
    for count in [0, 1, BACKLOG_OVER_TAIL] {
        for flush in [false, true] {
            for faults in [false, true] {
                bootstrap_failure(count, flush, faults)?;
            }
        }
    }
    Ok(())
}

fn bootstrap_failure(count: usize, flush: bool, faults: bool) -> TestResult {
    let case = WriterCase::new(if flush {
        Behavior::FlushError
    } else {
        Behavior::Zero
    })?;
    let mut consumer = WorkspaceDiagnosticConsumer::new(case.writer);
    let outcomes = backlog(count, faults);
    let roots = Cell::new(0);
    let error = consumer
        .boundary(bootstrap_and(outcomes), || {
            roots.set(roots.get() + 1);
            Ok(())
        })
        .require_failure("bootstrap sink must fail")?;
    assert_eq!(roots.get(), 0);
    assert_bootstrap_error(&error, count, flush, faults)?;
    assert_latched(&mut consumer, &error, &case.counts)?;
    drop(consumer);
    assert!(matches!(
        error.0.boundary.samples[0].record,
        DiagnosticRecord::Bootstrap(_)
    ));
    Ok(())
}

fn backlog(count: usize, faults: bool) -> Vec<WorkspaceEffectOutcome> {
    (0..count)
        .map(|index| {
            if faults && index + 1 == count {
                WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::OwnerBorrow)
            } else {
                WorkspaceEffectOutcome::Applied
            }
        })
        .collect()
}

fn assert_bootstrap_error(
    error: &crate::root_runtime::StorybookRootError,
    count: usize,
    flush: bool,
    faults: bool,
) -> TestResult {
    assert_eq!(error.0.boundary.samples.len(), count + 1);
    assert_eq!(error.0.boundary.acked_prefix, 0);
    let phase = if flush {
        DeliveryPhase::Flush
    } else {
        DeliveryPhase::Write
    };
    assert_eq!(error.0.delivery().ok_or("delivery")?.phase, phase);
    assert_eq!(
        matches!(error.0.primary, PrimaryFailure::EffectFault(_)),
        faults && count > 0
    );
    if faults && count > 0 {
        assert!(error.0.secondary_delivery.is_some());
        assert!(matches!(
            error.0.boundary.samples[count].record,
            DiagnosticRecord::Effect {
                outcome: WorkspaceEffectOutcome::Fault(_),
                ..
            }
        ));
    }
    Ok(())
}

fn assert_latched(
    consumer: &mut WorkspaceDiagnosticConsumer,
    error: &crate::root_runtime::StorybookRootError,
    counts: &super::writer::Counts,
) -> TestResult {
    let writes = counts.writes.get();
    let again = consumer
        .boundary(Vec::new(), || Ok(()))
        .require_failure("latched")?;
    assert!(Arc::ptr_eq(&error.0, &again.0));
    assert_eq!(counts.writes.get(), writes);
    Ok(())
}

#[test]
fn b33_all_ack_then_retain_failure_preserves_every_sample_consumer_unit() -> TestResult {
    let (_directory, mut consumer) = consumer()?;
    let records = bootstrap_and(
        (0..BACKLOG_OVER_TAIL)
            .map(|_| WorkspaceEffectOutcome::Applied)
            .collect(),
    );
    let error = consumer
        .boundary::<()>(records, || Err(super::domain_failure()))
        .require_failure("retain failure")?;
    drop(consumer);
    assert_eq!(error.0.boundary.samples.len(), BACKLOG_OVER_TAIL + 1);
    assert_eq!(error.0.boundary.acked_prefix, BACKLOG_OVER_TAIL + 1);
    assert!(matches!(error.0.primary, PrimaryFailure::Domain(_)));
    Ok(())
}

#[test]
fn initial_b33_tail_fault_outranks_first_write_and_flush_failure_consumer_unit() -> TestResult {
    bootstrap_failure(BACKLOG_OVER_TAIL, false, true)?;
    bootstrap_failure(BACKLOG_OVER_TAIL, true, true)
}

#[test]
fn multiple_faults_remain_in_order_even_when_delivery_succeeds_consumer_unit() -> TestResult {
    let (_directory, mut consumer) = consumer()?;
    let error = consumer
        .boundary(
            bootstrap_and(vec![
                WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::OwnerBorrow),
                WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::HostBorrow),
            ]),
            || Ok(()),
        )
        .require_failure("fatal even with successful File")?;
    assert_eq!(
        error.0.boundary.acked_prefix,
        error.0.boundary.samples.len()
    );
    assert_ordered_faults(&error);
    Ok(())
}

fn assert_ordered_faults(error: &crate::root_runtime::StorybookRootError) {
    let outcomes: Vec<_> = error
        .0
        .boundary
        .samples
        .iter()
        .filter_map(|sample| match &sample.record {
            DiagnosticRecord::Effect { outcome, .. } => Some(outcome),
            _ => None,
        })
        .collect();
    assert!(matches!(
        outcomes.as_slice(),
        [
            WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::OwnerBorrow),
            WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::HostBorrow)
        ]
    ));
}
