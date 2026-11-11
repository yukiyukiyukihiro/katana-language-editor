use super::writer::{Behavior, WriterCase};
use super::{FailureResultExt, TestResult};
use crate::host_types_runtime::host_workspace::{
    WorkspacePollReport,
    diagnostics::{
        DiagnosticRecord, PrimaryFailure, StorybookRootError, WorkspaceDiagnosticConsumer,
    },
};
use kle_storybook_host::{
    Activation, DocumentSelectionError, DocumentSelectionOutcome, DocumentSelectionReport,
    PendingDocumentOpenReport, WorkspaceOperation,
};
use std::{
    cell::Cell,
    mem::{Discriminant, discriminant},
    sync::Arc,
};

const INTERNAL_FAILURE_FRAME: u64 = 1;
const INVARIANT_CASE_COUNT: usize = 3;

#[test]
fn internal_invariant_poll_variants_terminalize_with_successful_file_consumer_unit() -> TestResult {
    for error in invariants() {
        invariant(error, false)?;
    }
    Ok(())
}

#[test]
fn internal_invariant_poll_is_primary_with_failed_file_delivery_secondary_consumer_unit()
-> TestResult {
    for error in invariants() {
        invariant(error, true)?;
    }
    Ok(())
}

fn invariants() -> [DocumentSelectionError; INVARIANT_CASE_COUNT] {
    [
        DocumentSelectionError::InvalidSlot { slot: 1, len: 0 },
        DocumentSelectionError::PathMismatch {
            slot: 0,
            registered: "registered.md".into(),
            requested: "requested.md".into(),
        },
        DocumentSelectionError::UnexpectedActivation {
            activation: Activation::Missing,
        },
    ]
}

fn invariant(error: DocumentSelectionError, sink_fails: bool) -> TestResult {
    let expected = discriminant(&error);
    let behavior = if sink_fails {
        Behavior::ReadOnly
    } else {
        Behavior::Normal
    };
    let case = WriterCase::new(behavior)?;
    let mut consumer = WorkspaceDiagnosticConsumer::new(case.writer);
    let terminal = consumer
        .complete(vec![record(error)], Ok(()))
        .require_failure("InternalFailure must terminate")?;
    assert_terminal(&terminal, sink_fails, expected)?;
    let io_counts = (case.counts.writes.get(), case.counts.flushes.get());
    assert_no_next_operation(&mut consumer, &terminal)?;
    assert_eq!(
        (case.counts.writes.get(), case.counts.flushes.get()),
        io_counts
    );
    drop(consumer);
    assert_terminal(&terminal, sink_fails, expected)
}

fn record(error: DocumentSelectionError) -> DiagnosticRecord {
    DiagnosticRecord::Poll(WorkspacePollReport {
        frame: INTERNAL_FAILURE_FRAME,
        repaint_requested: true,
        operation: Ok(WorkspaceOperation {
            binding_epoch: Ok(0),
            outcome: PendingDocumentOpenReport {
                popped: Some("requested.md".into()),
                repaint_required: true,
                selection: Some(DocumentSelectionReport {
                    outcome: DocumentSelectionOutcome::InternalFailure(error),
                    append_save: None,
                    unavailable: Vec::new(),
                }),
            },
        }),
    })
}

fn assert_terminal(
    error: &StorybookRootError,
    sink_fails: bool,
    expected: Discriminant<DocumentSelectionError>,
) -> TestResult {
    let PrimaryFailure::EffectFault(primary) = &error.0.primary else {
        return Err("domain sample must outrank diagnostic I/O".into());
    };
    assert!(Arc::ptr_eq(primary, &error.0.boundary.samples[0]));
    assert_eq!(discriminant(internal_variant(&primary.record)?), expected);
    assert_eq!(error.0.secondary_delivery.is_some(), sink_fails);
    assert_eq!(error.0.boundary.acked_prefix, usize::from(!sink_fails));
    if let Some(delivery) = &error.0.secondary_delivery {
        assert!(delivery.source.raw_os_error().is_some());
        assert!(Arc::ptr_eq(&delivery.sample, primary));
    }
    Ok(())
}

fn internal_variant(record: &DiagnosticRecord) -> TestResult<&DocumentSelectionError> {
    let DiagnosticRecord::Poll(report) = record else {
        return Err("poll".into());
    };
    let operation = report.operation.as_ref().map_err(|error| *error)?;
    let selection = operation.outcome.selection.as_ref().ok_or("selection")?;
    match &selection.outcome {
        DocumentSelectionOutcome::InternalFailure(error) => Ok(error),
        _ => Err("typed internal cause lost".into()),
    }
}

fn assert_no_next_operation(
    consumer: &mut WorkspaceDiagnosticConsumer,
    first: &StorybookRootError,
) -> TestResult {
    let calls = Cell::new(0);
    let next = consumer
        .boundary(Vec::new(), || {
            calls.set(1);
            Ok(())
        })
        .require_failure("same terminal")?;
    assert_eq!(calls.get(), 0);
    assert!(Arc::ptr_eq(&first.0, &next.0));
    Ok(())
}
