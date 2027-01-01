use super::WindowErrorContract;
use crate::host_types_runtime::host_workspace::diagnostics::{DiagnosticRecord, PrimaryFailure};
use crate::root_runtime::{AdapterFailure, AppDomainError, StorybookRootError};
use crate::window::{WindowExitError, WindowLifecycleFailure};
use katana_language_editor_egui::{
    EguiTextCommandSurfaceEditorError, HostProjectionBindingError, HostProjectionProviderError,
};
use std::{error::Error, sync::Arc};

type TestResult = Result<(), Box<dyn Error>>;

impl WindowErrorContract {
    pub(crate) fn inspect_poisoned_host(
        error: &WindowExitError,
        first: &StorybookRootError,
        native_source: *const dyn Error,
    ) -> TestResult {
        let lifecycle: Option<&WindowLifecycleFailure> = error.lifecycle();
        let native: Option<&eframe::Error> = error.native();
        let poisoned: bool = error.poisoned();
        let Some(WindowLifecycleFailure::Host(host)) = lifecycle else {
            return Err("poisoned typed lifecycle missing outside window".into());
        };
        assert!(poisoned);
        assert!(Arc::ptr_eq(&host.0, &first.0));
        Self::inspect_creator_source(native, native_source)?;
        Self::inspect_lifecycle_source(error, lifecycle.ok_or("lifecycle")?)
    }

    pub(crate) fn inspect_poisoned_raw_host(
        error: &WindowExitError,
        first: &StorybookRootError,
        native_source: *const dyn Error,
    ) -> TestResult {
        Self::inspect_poisoned_host(error, first, native_source)?;
        Self::inspect_raw_retain(first)?;
        Self::inspect_bootstrap_boundary(first)
    }

    fn inspect_bootstrap_boundary(first: &StorybookRootError) -> TestResult {
        assert!(!first.0.boundary.samples.is_empty());
        assert_eq!(
            first.0.boundary.acked_prefix,
            first.0.boundary.samples.len()
        );
        assert!(first.0.secondary_delivery.is_none());
        assert!(matches!(
            first
                .0
                .boundary
                .samples
                .first()
                .map(|sample| &sample.record),
            Some(DiagnosticRecord::Bootstrap(_))
        ));
        Ok(())
    }

    fn inspect_raw_retain(first: &StorybookRootError) -> TestResult {
        let PrimaryFailure::Domain(AppDomainError::WorkspaceAdapter(AdapterFailure::Retain(raw))) =
            &first.0.primary
        else {
            return Err("poison lost original typed workspace retain error".into());
        };
        assert!(matches!(
            raw.raw(),
            EguiTextCommandSurfaceEditorError::Binding(HostProjectionBindingError::Provider(
                HostProjectionProviderError::Provider(
                    kle_storybook_host::WorkspaceProjectionError::OwnerBorrow
                )
            ))
        ));
        Ok(())
    }

    fn inspect_creator_source(
        native: Option<&eframe::Error>,
        expected: *const dyn Error,
    ) -> TestResult {
        let Some(eframe::Error::AppCreation(creator)) = native else {
            return Err("poison lost original native AppCreation value".into());
        };
        let source = creator.as_ref().source().ok_or("native source missing")?;
        /* WHY: 型消去前の同一source objectを安全に比較し、元原因を再構築しない。 */
        assert!(std::ptr::addr_eq(std::ptr::from_ref(source), expected));
        Ok(())
    }

    fn inspect_lifecycle_source(
        error: &WindowExitError,
        lifecycle: &WindowLifecycleFailure,
    ) -> TestResult {
        let source = error.source().ok_or("exit source missing")?;
        let expected: &dyn Error = lifecycle;
        assert!(std::ptr::addr_eq(source, expected));
        Ok(())
    }
}
