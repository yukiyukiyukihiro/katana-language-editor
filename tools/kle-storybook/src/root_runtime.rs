use crate::host_types::StorybookRootFrame;
#[path = "root_dispatch_evidence.rs"]
mod root_dispatch_evidence;
#[path = "root_runtime_frame.rs"]
mod root_runtime_frame;
use interactive_evidence::validate_interactive_evidence;
use katana_language_editor_egui::{
    EguiTextCommandSurfaceEditor, HostProjectionProvider, KucRootBindingReceipt,
    UnforwardedKucFrame,
};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRootFrame,
};
pub(crate) use root_dispatch_evidence::StorybookGenericRootForwarder;
use std::path::Path;
mod adapter_error;
mod domain_error;
mod interactive_evidence;
mod raw_error;
mod workspace_projection;
pub(crate) use crate::host_types_runtime::host_workspace::diagnostics::StorybookRootError;
pub(crate) use adapter_error::{AdapterFailure, IntoAppAdapterFailure, StorybookForwardError};
pub(crate) use domain_error::{AppDomainError, StorybookEvidenceError};
pub(crate) use raw_error::RawDebugError;
pub(crate) use workspace_projection::WorkspaceProjection;

pub(crate) trait StorybookProjection {
    fn prepare_unforwarded(&mut self) -> Result<(), AppDomainError>;
    fn prepared_activity(&self) -> bool;
    fn show_current_unforwarded(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Result<UnforwardedKucFrame, AppDomainError>;
    fn forward_unforwarded(
        &mut self,
        frame: UnforwardedKucFrame,
    ) -> Result<(EguiTextCommandSurfaceHostRootFrame, KucRootBindingReceipt), AppDomainError>;
    fn show_interactive(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Result<KucRootBindingReceipt, AppDomainError> {
        self.show_interactive_with_locator(ui, &mut |_| {})
    }

    fn show_interactive_with_locator(
        &mut self,
        ui: &mut egui::Ui,
        callback: &mut dyn FnMut(
            &katana_ui_core::egui::text_command_surface::KucInteractionLocator,
        ),
    ) -> Result<KucRootBindingReceipt, AppDomainError> {
        self.show_interactive_with_closed_frame(ui, &mut |frame| {
            callback(frame.interaction_locator());
        })
    }

    fn show_interactive_with_closed_frame(
        &mut self,
        ui: &mut egui::Ui,
        callback: &mut dyn FnMut(EguiTextCommandSurfaceHostRootFrame),
    ) -> Result<KucRootBindingReceipt, AppDomainError>;

    fn show_write_artifact_and_forward_once(
        &mut self,
        ui: &mut egui::Ui,
        output_dir: &Path,
        stage_id: &str,
        callback: &mut dyn FnMut(
            &katana_ui_core::egui::text_command_surface::KucInteractionLocator,
        ),
    ) -> Result<StorybookRootFrame, AppDomainError>;
}

pub(crate) struct InjectedProjection<Provider> {
    editor: EguiTextCommandSurfaceEditor<Provider>,
}

impl<Provider> InjectedProjection<Provider>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
    Provider::Error: IntoAppAdapterFailure,
{
    pub(crate) fn new(provider: Provider) -> Result<Self, AppDomainError> {
        EguiTextCommandSurfaceEditor::new(provider)
            .map(|editor| Self { editor })
            .map_err(Provider::Error::retain_error)
    }
}

impl<Provider> StorybookProjection for InjectedProjection<Provider>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
    Provider::Error: IntoAppAdapterFailure,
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

    fn show_current_unforwarded(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Result<UnforwardedKucFrame, AppDomainError> {
        self.editor
            .show_current_unforwarded(ui)
            .map_err(Provider::Error::retain_error)
    }

    fn forward_unforwarded(
        &mut self,
        frame: UnforwardedKucFrame,
    ) -> Result<(EguiTextCommandSurfaceHostRootFrame, KucRootBindingReceipt), AppDomainError> {
        let mut forwarder = StorybookGenericRootForwarder::default();
        let (closed, receipt) = self
            .editor
            .forward_unforwarded(frame, &mut forwarder)
            .map_err(Provider::Error::frame_error)?;
        validate_interactive_evidence(&receipt, forwarder)?;
        Ok((closed, receipt))
    }
    fn show_interactive_with_closed_frame(
        &mut self,
        ui: &mut egui::Ui,
        callback: &mut dyn FnMut(EguiTextCommandSurfaceHostRootFrame),
    ) -> Result<KucRootBindingReceipt, AppDomainError> {
        let mut forwarder = StorybookGenericRootForwarder::default();
        let (frame, receipt) = self
            .editor
            .show_with_closed_frame(ui, &mut forwarder)
            .map_err(Provider::Error::frame_error)?;
        validate_interactive_evidence(&receipt, forwarder)?;
        callback(frame);
        Ok(receipt)
    }

    fn show_write_artifact_and_forward_once(
        &mut self,
        ui: &mut egui::Ui,
        output_dir: &Path,
        stage_id: &str,
        callback: &mut dyn FnMut(
            &katana_ui_core::egui::text_command_surface::KucInteractionLocator,
        ),
    ) -> Result<StorybookRootFrame, AppDomainError> {
        let mut forwarder = StorybookGenericRootForwarder::default();
        root_runtime_frame::show_editor_frame(
            &mut self.editor,
            ui,
            output_dir,
            stage_id,
            &mut forwarder,
            callback,
        )
        .map(|(artifact, receipt)| {
            root_runtime_frame::build_root_frame(artifact, receipt, forwarder)
        })
        .map_err(Provider::Error::frame_error)?
    }
}

#[cfg(test)]
#[path = "root_runtime_interactive_tests.rs"]
mod interactive_tests;

#[cfg(test)]
#[path = "root_runtime_error_tests.rs"]
mod error_tests;
