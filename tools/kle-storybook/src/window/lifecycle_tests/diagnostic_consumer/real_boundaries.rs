use super::FailureResultExt;
use super::real_effects::RealEffects;
use super::{LONG_FRAME_COUNT, TestResult};
use crate::host_types_runtime::host_workspace::diagnostics::{
    DiagnosticRecord, PrimaryFailure, WorkspaceDiagnosticConsumer,
};
use kle_storybook_host::WorkspaceEffectOutcome;
use std::fs::File;
mod initial_backlog;

#[test]
fn same_lease_selection34_keeps_real_effects_legal_without_quota_integration() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut source = RealEffects::new(directory.path())?;
    let before = std::fs::read(directory.path().join("document.md"))?;
    for _ in 0..LONG_FRAME_COUNT {
        source.select(false)?;
    }
    let records = source.workspace.effect_records(0);
    assert!(records.len() >= LONG_FRAME_COUNT);
    assert!(records.iter().all(|record| matches!(
        record,
        DiagnosticRecord::Effect {
            outcome: WorkspaceEffectOutcome::Applied,
            ..
        }
    )));
    assert_eq!(std::fs::read(directory.path().join("document.md"))?, before);
    assert_real_selection(&source)?;
    let mut consumer = WorkspaceDiagnosticConsumer::new(Box::new(File::create(
        directory.path().join("sink.log"),
    )?));
    consumer.complete(records, Ok(()))?;
    assert!(consumer.delivered().len() <= LONG_FRAME_COUNT - 2);
    assert!(consumer.delivered_count() >= LONG_FRAME_COUNT);
    assert!(source.workspace.effects.drain().is_empty());
    Ok(())
}

fn assert_real_selection(source: &RealEffects) -> TestResult {
    let owner = source.workspace.owner.try_borrow()?;
    let kle_storybook_host::ActiveDocumentView::Text { state, .. } = owner.view().active else {
        return Err("active text".into());
    };
    assert_ne!(state.selection.anchor, state.selection.focus);
    assert!(!state.text.is_empty());
    Ok(())
}

#[test]
fn raw_kuc_same_frame_fault_forward_then_file_ack_owns_boundary_after_drop_integration()
-> TestResult {
    let directory = tempfile::tempdir()?;
    let mut source = RealEffects::new(directory.path())?;
    let domain = source.fault_selection()?;
    let records = source.workspace.effect_records(0);
    assert_fault_record(&records);
    let mut consumer = WorkspaceDiagnosticConsumer::new(Box::new(File::create(
        directory.path().join("sink.log"),
    )?));
    let error = consumer
        .complete::<()>(records, Err(domain))
        .require_failure("forward fault")?;
    drop(source);
    drop(consumer);
    assert_forwarded_fault_ownership(&error)
}

fn assert_fault_record(records: &[DiagnosticRecord]) {
    assert!(records.iter().any(|record| matches!(
        record,
        DiagnosticRecord::Effect {
            outcome: WorkspaceEffectOutcome::Fault(_),
            ..
        }
    )));
}

fn assert_forwarded_fault_ownership(error: &crate::root_runtime::StorybookRootError) -> TestResult {
    assert_eq!(
        error.0.boundary.acked_prefix,
        error.0.boundary.samples.len()
    );
    assert!(matches!(error.0.primary, PrimaryFailure::Domain(_)));
    assert!(error.0.secondary_delivery.is_none());
    assert!(error.0.boundary.samples.iter().any(|sample| matches!(
        sample.record,
        DiagnosticRecord::Effect {
            outcome: WorkspaceEffectOutcome::Fault(_),
            ..
        }
    )));
    Ok(())
}
