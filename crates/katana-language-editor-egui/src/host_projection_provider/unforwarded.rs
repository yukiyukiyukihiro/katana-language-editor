use super::{HostProjectionBinding, HostProjectionBindingError, HostProjectionProvider};
use crate::{ForwardedObservedKucFrame, UnforwardedKucFrame};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, KucRootEventBatchForwarder,
};
use std::convert::Infallible;

type ObservedFrameResult<P, F> =
    Result<ForwardedObservedKucFrame, HostProjectionBindingError<P, F>>;

impl<Provider> HostProjectionBinding<Provider>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
{
    pub(crate) fn projection_provider(&self) -> &Provider {
        &self.provider
    }

    pub(crate) fn retained_root(&mut self) -> &mut crate::KucRootBinding {
        &mut self.binding
    }

    pub fn synchronize_projection(
        &mut self,
    ) -> Result<bool, HostProjectionBindingError<Provider::Error, Infallible>> {
        let lease = self
            .provider
            .synchronize_lease()
            .map_err(HostProjectionBindingError::Provider)?;
        self.binding
            .synchronize_projection(lease)
            .map_err(HostProjectionBindingError::Frame)
    }

    pub fn show_current_unforwarded(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Result<UnforwardedKucFrame, HostProjectionBindingError<Provider::Error, Infallible>> {
        self.binding
            .show_current_unforwarded(ui)
            .map_err(HostProjectionBindingError::Frame)
    }

    pub fn forward_unforwarded<Forwarder: KucRootEventBatchForwarder>(
        &mut self,
        frame: UnforwardedKucFrame,
        forwarder: &mut Forwarder,
    ) -> super::HostProjectionClosedFrameResult<Provider::Error, Forwarder::Error> {
        self.binding
            .forward_unforwarded(frame, forwarder)
            .map_err(HostProjectionBindingError::Frame)
    }

    pub fn forward_observed_unforwarded<Forwarder: KucRootEventBatchForwarder>(
        &mut self,
        frame: UnforwardedKucFrame,
        forwarder: &mut Forwarder,
    ) -> ObservedFrameResult<Provider::Error, Forwarder::Error> {
        self.binding
            .forward_observed_unforwarded(frame, forwarder)
            .map_err(HostProjectionBindingError::Frame)
    }
}
