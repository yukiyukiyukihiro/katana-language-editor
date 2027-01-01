use super::{
    AdapterFailure, AppDomainError, RawDebugError, StorybookEvidenceError, StorybookForwardError,
    StorybookRootError,
};
use crate::host_types_runtime::host_workspace::diagnostics::{
    AppTerminalFailure, DeliveryFailure, DiagnosticRecord, DiagnosticSample, PrimaryFailure,
    TerminalBoundary,
};
use katana_ui_core::egui::text_command_surface::FullTextCommandSurfaceScenarioError;
use kle_storybook_host::{HostError, WorkspaceProjectionError};
use std::error::Error;

#[path = "root_runtime_error_tests/binding_paths.rs"]
mod binding_paths;
#[path = "root_runtime_error_tests/providers.rs"]
mod providers;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn concrete_native_boundary_types_are_send_sync_static_and_error_unit() {
    assert_send_sync::<AdapterFailure<WorkspaceProjectionError>>();
    assert_send_sync::<AdapterFailure<HostError>>();
    assert_send_sync::<AdapterFailure<FullTextCommandSurfaceScenarioError>>();
    assert_send_sync::<StorybookForwardError>();
    assert_send_sync::<DiagnosticRecord>();
    assert_send_sync::<kle_storybook_host::WorkspaceBootstrapReport>();
    assert_send_sync::<kle_storybook_host::WorkspaceEffectOutcome>();
    assert_send_sync::<crate::host_types_runtime::host_workspace::WorkspacePollReport>();
    assert_send_sync::<TerminalBoundary>();
    assert_send_sync::<DiagnosticSample>();
    assert_send_sync::<AppTerminalFailure>();
    assert_send_sync::<StorybookRootError>();
    assert_error::<AdapterFailure<WorkspaceProjectionError>>();
    assert_error::<AdapterFailure<HostError>>();
    assert_error::<AdapterFailure<FullTextCommandSurfaceScenarioError>>();
    assert_error::<PrimaryFailure>();
    assert_error::<DeliveryFailure>();
    assert_error::<AppTerminalFailure>();
    assert_error::<StorybookRootError>();
    assert_error::<AppDomainError>();
}

fn assert_send_sync<T: Send + Sync + 'static>() {}
fn assert_error<T: Error + 'static>() {}

#[derive(Debug)]
struct DebugOnly;

#[test]
fn debug_only_raw_value_does_not_require_error_implementation_unit() {
    let raw = RawDebugError::new(DebugOnly);
    assert_error::<RawDebugError<DebugOnly>>();
    assert_eq!(raw.to_string(), "DebugOnly");
    assert!(raw.source().is_none());
    assert!(matches!(raw.raw(), DebugOnly));
}

#[test]
fn sample_manual_debug_keeps_non_debug_workspace_operation_typed_unit() -> TestResult {
    let sample = poll_sample();
    let DiagnosticRecord::Poll(report) = &sample.record else {
        return Err("poll".into());
    };
    let operation = report.operation.as_ref().map_err(|error| *error)?;
    assert_eq!(operation.binding_epoch, Ok(0));
    assert!(!format!("{sample:?}").is_empty());
    Ok(())
}

fn poll_sample() -> DiagnosticSample {
    use crate::host_types_runtime::host_workspace::{
        WorkspacePollReport, diagnostics::Disposition,
    };
    let operation = kle_storybook_host::WorkspaceOperation {
        binding_epoch: Ok(0),
        outcome: kle_storybook_host::PendingDocumentOpenReport {
            popped: None,
            selection: None,
            repaint_required: false,
        },
    };
    DiagnosticSample {
        disposition: Disposition::Observed,
        record: DiagnosticRecord::Poll(WorkspacePollReport {
            frame: 0,
            operation: Ok(operation),
            repaint_requested: false,
        }),
    }
}

#[test]
fn all_evidence_failures_keep_typed_cause_unit() {
    use super::root_dispatch_evidence::StorybookDispatchEvidenceError;
    let failures = [
        StorybookEvidenceError::Dispatch(StorybookDispatchEvidenceError::MissingDispatchReceipt),
        StorybookEvidenceError::NotConsumed,
        StorybookEvidenceError::DispatchMismatch,
        StorybookEvidenceError::CardinalityExceeded,
    ];
    for failure in failures {
        let leaf = AppDomainError::Evidence(failure);
        assert!(leaf.source().is_some());
        assert!(!leaf.to_string().is_empty());
    }
}
