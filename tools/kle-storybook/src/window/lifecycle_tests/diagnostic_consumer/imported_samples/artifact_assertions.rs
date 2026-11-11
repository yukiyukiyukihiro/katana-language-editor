use super::TestResult;
use crate::host_types_runtime::host_workspace::diagnostics::{DiagnosticRecord, PrimaryFailure};
use crate::root_runtime::AppDomainError;
use kle_storybook_host::WorkspaceEffectOutcome;
use std::error::Error;

pub(super) fn assert_artifact_primary(
    error: &crate::root_runtime::StorybookRootError,
) -> TestResult {
    let PrimaryFailure::Domain(AppDomainError::WorkspaceAdapter(adapter)) = &error.0.primary else {
        return Err("raw workspace adapter primary".into());
    };
    assert!(adapter.artifact_error().is_some());
    let io = adapter.artifact_io().ok_or("original artifact io")?;
    assert!(io.raw_os_error().is_some());
    assert!(is_original_io(
        adapter.source().ok_or("artifact source")?,
        io
    ));
    assert_artifact_source_chain(error, io)?;
    Ok(())
}

const ARTIFACT_IO_SOURCE_HOPS: usize = 5;

fn assert_artifact_source_chain(
    error: &crate::root_runtime::StorybookRootError,
    io: &std::io::Error,
) -> TestResult {
    let mut source: &dyn Error = error;
    for _ in 0..ARTIFACT_IO_SOURCE_HOPS {
        source = source.source().ok_or("original artifact source chain")?;
    }
    assert!(is_original_io(source, io));
    Ok(())
}

fn is_original_io(source: &(dyn Error + 'static), expected: &std::io::Error) -> bool {
    /* WHY: dyn Errorのwide pointerはvtable複製で不一致になり得るため、具体型のaddressを比較する。 */
    source
        .downcast_ref::<std::io::Error>()
        .is_some_and(|actual| std::ptr::eq(actual, expected))
}

pub(super) fn assert_import(
    error: &crate::root_runtime::StorybookRootError,
    reject: bool,
    readonly: bool,
) -> TestResult {
    assert_import_samples(error, reject)?;
    assert_import_acknowledgement(error, readonly)
}

fn assert_import_samples(
    error: &crate::root_runtime::StorybookRootError,
    reject: bool,
) -> TestResult {
    assert!(!error.0.boundary.samples.is_empty());
    assert!(
        error
            .0
            .boundary
            .samples
            .iter()
            .any(|sample| match &sample.record {
                DiagnosticRecord::Effect { outcome, .. } =>
                    if reject {
                        matches!(outcome, WorkspaceEffectOutcome::Rejected(_))
                    } else {
                        matches!(outcome, WorkspaceEffectOutcome::Applied)
                    },
                _ => false,
            })
    );
    Ok(())
}

fn assert_import_acknowledgement(
    error: &crate::root_runtime::StorybookRootError,
    readonly: bool,
) -> TestResult {
    if readonly {
        let secondary = error
            .0
            .secondary_delivery
            .as_ref()
            .ok_or("secondary sink io")?;
        assert!(secondary.source.raw_os_error().is_some());
        assert_eq!(error.0.boundary.acked_prefix, 0);
    } else {
        assert_eq!(
            error.0.boundary.acked_prefix,
            error.0.boundary.samples.len()
        );
    }
    Ok(())
}

#[cfg(test)]
mod identity_tests {
    use super::is_original_io;

    #[test]
    fn same_io_object_is_accepted_unit() {
        let error = std::io::Error::other("original");
        let source: &dyn std::error::Error = &error;
        assert!(is_original_io(source, &error));
    }

    #[test]
    fn different_io_with_identical_message_is_rejected_unit() {
        let original = std::io::Error::other("same message");
        let replacement = std::io::Error::other("same message");
        assert!(!is_original_io(&replacement, &original));
        assert!(!is_original_io(&std::fmt::Error, &original));
    }
}
