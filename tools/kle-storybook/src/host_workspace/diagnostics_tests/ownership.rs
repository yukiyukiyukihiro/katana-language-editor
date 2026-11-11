use super::FailureResultExt;
use super::writer::{Behavior, WriterCase};
use super::{TestResult, consumer, domain_failure, effects};
use crate::host_types_runtime::host_workspace::diagnostics::{
    DiagnosticRecord, PrimaryFailure, WorkspaceDiagnosticConsumer,
};
use kle_storybook_host::{
    HostError, WorkspaceEffectOutcome, WorkspaceProjectionError, WorkspaceRejection,
};

#[test]
fn all_effect_variants_acked_then_domain_error_survive_consumer_drop_unit() -> TestResult {
    let (_directory, mut consumer) = consumer()?;
    let error = consumer
        .complete::<()>(
            effects(vec![
                WorkspaceEffectOutcome::Applied,
                WorkspaceEffectOutcome::Rejected(WorkspaceRejection::OldProjection),
                WorkspaceEffectOutcome::OperationRejected(HostError::MixedExternalWrites),
                WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::OwnerBorrow),
            ]),
            Err(domain_failure()),
        )
        .require_failure("domain failure")?;
    drop(consumer);
    assert_owned_effects(&error);
    assert!(matches!(error.0.primary, PrimaryFailure::Domain(_)));
    Ok(())
}

fn assert_owned_effects(error: &crate::root_runtime::StorybookRootError) {
    assert_eq!(
        error.0.boundary.acked_prefix,
        error.0.boundary.samples.len()
    );
    let records: Vec<_> = error
        .0
        .boundary
        .samples
        .iter()
        .map(|sample| &sample.record)
        .collect();
    assert_variant_order(&records);
}

fn assert_variant_order(records: &[&DiagnosticRecord]) {
    assert!(matches!(
        records,
        [
            DiagnosticRecord::Effect {
                outcome: WorkspaceEffectOutcome::Applied,
                ..
            },
            DiagnosticRecord::Effect {
                outcome: WorkspaceEffectOutcome::Rejected(_),
                ..
            },
            DiagnosticRecord::Effect {
                outcome: WorkspaceEffectOutcome::OperationRejected(_),
                ..
            },
            DiagnosticRecord::Effect {
                outcome: WorkspaceEffectOutcome::Fault(_),
                ..
            },
        ]
    ));
}

#[test]
fn original_domain_is_primary_readonly_cause_is_secondary_consumer_unit() -> TestResult {
    let case = WriterCase::new(Behavior::AfterFirstAck)?;
    let mut consumer = WorkspaceDiagnosticConsumer::new(case.writer);
    let error = consumer
        .complete::<()>(
            super::bootstrap_and(vec![WorkspaceEffectOutcome::Applied]),
            Err(domain_failure()),
        )
        .require_failure("both failures")?;
    assert!(matches!(error.0.primary, PrimaryFailure::Domain(_)));
    let delivery = error.0.secondary_delivery.as_ref().ok_or("secondary")?;
    assert!(delivery.source.raw_os_error().is_some());
    assert_eq!(error.0.boundary.acked_prefix, 1);
    assert!(std::sync::Arc::ptr_eq(
        &delivery.sample,
        &error.0.boundary.samples[1]
    ));
    drop(consumer);
    assert_eq!(error.0.boundary.samples.len(), 2);
    Ok(())
}
