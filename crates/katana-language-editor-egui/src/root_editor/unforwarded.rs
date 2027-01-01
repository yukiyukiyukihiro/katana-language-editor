use super::{
    EguiTextCommandSurfaceEditor, EguiTextCommandSurfaceEditorError, HostProjectionProvider,
};
use crate::{ForwardedObservedKucFrame, UnforwardedKucFrame};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, KucRootEventBatchForwarder,
};
use std::convert::Infallible;

type ObservedFrameResult<P, F> =
    Result<ForwardedObservedKucFrame, EguiTextCommandSurfaceEditorError<P, F>>;

impl<Provider> EguiTextCommandSurfaceEditor<Provider>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
{
    pub fn projection_provider(&self) -> &Provider {
        self.binding.projection_provider()
    }

    pub fn synchronize_projection(
        &mut self,
    ) -> Result<bool, EguiTextCommandSurfaceEditorError<Provider::Error, Infallible>> {
        self.binding
            .synchronize_projection()
            .map_err(EguiTextCommandSurfaceEditorError::Binding)
    }

    pub fn show_current_unforwarded(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Result<UnforwardedKucFrame, EguiTextCommandSurfaceEditorError<Provider::Error, Infallible>>
    {
        self.binding
            .show_current_unforwarded(ui)
            .map_err(EguiTextCommandSurfaceEditorError::Binding)
    }

    pub fn forward_unforwarded<Forwarder: KucRootEventBatchForwarder>(
        &mut self,
        frame: UnforwardedKucFrame,
        forwarder: &mut Forwarder,
    ) -> super::EguiTextCommandSurfaceEditorClosedFrameResult<Provider::Error, Forwarder::Error>
    {
        self.binding
            .forward_unforwarded(frame, forwarder)
            .map_err(EguiTextCommandSurfaceEditorError::Binding)
    }

    pub fn forward_observed_unforwarded<Forwarder: KucRootEventBatchForwarder>(
        &mut self,
        frame: UnforwardedKucFrame,
        forwarder: &mut Forwarder,
    ) -> ObservedFrameResult<Provider::Error, Forwarder::Error> {
        self.binding
            .forward_observed_unforwarded(frame, forwarder)
            .map_err(EguiTextCommandSurfaceEditorError::Binding)
    }
}
