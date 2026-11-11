use super::{AppCase, INITIAL, StorybookRootError, TestResult};
use crate::host_types_runtime::host_workspace::diagnostics::{
    DeliveryPhase, DiagnosticRecord, Disposition, PrimaryFailure,
};
use kle_storybook_host::{DocumentState, WorkspaceEffectOutcome};
use std::{error::Error, io, sync::Arc};

const DELIVERY_IO_SOURCE_HOPS: usize = 4;

pub(super) fn assert_selection(case: &AppCase, before: &DocumentState) -> TestResult {
    let after = case.active_state()?;
    assert_ne!(after.selection, before.selection);
    assert_eq!(after.selection.anchor, 0);
    assert_eq!(after.selection.focus, INITIAL.len());
    assert_eq!(after.text, before.text);
    assert_eq!(after.revision, before.revision);
    assert_eq!(after.read_only, before.read_only);
    assert_eq!(after.dirty, before.dirty);
    assert_eq!(after.undo_len, before.undo_len);
    assert_eq!(after.redo_len, before.redo_len);
    assert_eq!(std::fs::read_to_string(case.document())?, INITIAL);
    Ok(())
}

pub(super) fn assert_delivery(
    error: &StorybookRootError,
    frame: u64,
) -> TestResult<*const io::Error> {
    let PrimaryFailure::Delivery(delivery) = &error.0.primary else {
        return Err("primary is not the original delivery failure".into());
    };
    assert_eq!(delivery.phase, DeliveryPhase::Write);
    assert!(delivery.source.raw_os_error().is_some());
    assert!(error.0.secondary_delivery.is_none());
    assert_eq!(error.0.boundary.acked_prefix, 0);
    let first = error.0.boundary.samples.first().ok_or("missing sample")?;
    assert!(Arc::ptr_eq(&delivery.sample, first));
    assert_applied_boundary(error, frame);
    assert_io_source(error, &delivery.source)?;
    Ok(std::ptr::from_ref(&delivery.source))
}

fn assert_applied_boundary(error: &StorybookRootError, expected_frame: u64) {
    assert!(!error.0.boundary.samples.is_empty());
    for sample in &error.0.boundary.samples {
        assert_eq!(sample.disposition, Disposition::Observed);
        assert!(matches!(
            &sample.record,
            DiagnosticRecord::Effect {
                frame,
                outcome: WorkspaceEffectOutcome::Applied,
            } if *frame == expected_frame
        ));
    }
}

fn assert_io_source(error: &StorybookRootError, original: &io::Error) -> TestResult {
    let mut source: &dyn Error = error;
    for _ in 0..DELIVERY_IO_SOURCE_HOPS {
        source = source.source().ok_or("missing original delivery source")?;
    }
    let actual = source
        .downcast_ref::<io::Error>()
        .ok_or("delivery source is not io::Error")?;
    assert!(std::ptr::eq(actual, original));
    Ok(())
}
