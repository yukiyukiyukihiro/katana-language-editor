#[path = "root_dispatch_evidence.rs"]
mod root_dispatch_evidence;
#[path = "root_runtime_frame.rs"]
mod root_runtime_frame;
use interactive_evidence::{dispatch_evidence, validate_interactive_evidence};
use katana_language_editor_egui::{EguiTextCommandSurfaceEditor, HostProjectionProvider};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, FullTextCommandSurfaceScenarioError,
};
pub(crate) use root_dispatch_evidence::StorybookGenericRootForwarder;
pub(crate) use root_runtime_frame::{FinishedRoot, RootPass};
mod adapter_error;
mod domain_error;
mod interactive_evidence;
mod raw_error;
mod standalone_projection;
mod workspace_projection;
pub(crate) use crate::host_types_runtime::host_workspace::diagnostics::StorybookRootError;
pub(crate) use adapter_error::{AdapterFailure, IntoAppAdapterFailure, StorybookForwardError};
pub(crate) use domain_error::{AppDomainError, StorybookEvidenceError};
pub(crate) use raw_error::RawDebugError;
pub(crate) use standalone_projection::StandaloneProjection;
pub(crate) use workspace_projection::WorkspaceProjection;

pub(crate) trait StorybookProjection {
    fn prepare_unforwarded(&mut self) -> Result<(), AppDomainError>;
    fn prepared_activity(&self) -> bool;
    fn show_current_unforwarded(&mut self, ui: &mut egui::Ui) -> Result<RootPass, AppDomainError>;
    fn forward_unforwarded(&mut self, frame: RootPass) -> Result<FinishedRoot, AppDomainError>;
    fn cancel_unforwarded(&mut self);
}

pub(crate) struct InjectedProjection<Provider> {
    editor: EguiTextCommandSurfaceEditor<Provider>,
}

impl<Provider> InjectedProjection<Provider>
where
    Provider: HostProjectionProvider<
            Lease = EguiTextCommandSurfaceHostProjectionLease,
            Error = FullTextCommandSurfaceScenarioError,
        >,
{
    pub(crate) fn new(provider: Provider) -> Result<Self, AppDomainError> {
        EguiTextCommandSurfaceEditor::new(provider)
            .map(|editor| Self { editor })
            .map_err(Provider::Error::retain_error)
    }
}

impl<Provider> StorybookProjection for InjectedProjection<Provider>
where
    Provider: HostProjectionProvider<
            Lease = EguiTextCommandSurfaceHostProjectionLease,
            Error = FullTextCommandSurfaceScenarioError,
        >,
{
    fn prepared_activity(&self) -> bool {
        false
    }

    fn prepare_unforwarded(&mut self) -> Result<(), AppDomainError> {
        self.editor
            .synchronize_projection()
            .map(|_| ())
            .map_err(Provider::Error::retain_error)
    }

    fn show_current_unforwarded(&mut self, ui: &mut egui::Ui) -> Result<RootPass, AppDomainError> {
        self.editor
            .show_current_unforwarded(ui)
            .map(RootPass::Scenario)
            .map_err(Provider::Error::retain_error)
    }

    fn forward_unforwarded(&mut self, frame: RootPass) -> Result<FinishedRoot, AppDomainError> {
        let RootPass::Scenario(frame) = frame else {
            return Err(AppDomainError::WrongStage);
        };
        let mut forwarder = StorybookGenericRootForwarder::default();
        let observed = self
            .editor
            .forward_observed_unforwarded(frame, &mut forwarder)
            .map_err(Provider::Error::frame_error)?;
        let (before, closed, receipt) = observed.into_parts();
        let dispatch = dispatch_evidence(forwarder)?;
        validate_interactive_evidence(&receipt, &dispatch)?;
        Ok(FinishedRoot {
            before,
            closed,
            receipt,
            dispatch,
            input: None,
        })
    }

    fn cancel_unforwarded(&mut self) {}
}

#[cfg(test)]
#[path = "root_runtime_interactive_tests.rs"]
mod interactive_tests;

#[cfg(test)]
#[path = "root_runtime_error_tests.rs"]
mod error_tests;
