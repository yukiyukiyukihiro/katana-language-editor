use super::{HostProjectionBinding, HostProjectionBindingError, HostProjectionProvider};
use crate::before_input::{BeforeInputError, HostProjectionBeforeInputResult};
use egui::Ui;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, KucRootEventBatchForwarder,
    KucUiSelectionObservation,
};

impl<Provider> HostProjectionBinding<Provider>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
{
    pub fn show_with_before_input_observer<Forwarder, Observer, ObserverError>(
        &mut self,
        ui: &mut Ui,
        forwarder: &mut Forwarder,
        observer: Observer,
    ) -> HostProjectionBeforeInputResult<Provider::Error, Forwarder::Error, ObserverError>
    where
        Forwarder: KucRootEventBatchForwarder,
        Observer: FnOnce(KucUiSelectionObservation) -> Result<(), ObserverError>,
    {
        let lease = self
            .provider
            .synchronize_lease()
            .map_err(HostProjectionBindingError::Provider)
            .map_err(BeforeInputError::Frame)?;
        self.binding
            .show_with_before_input_observer(lease, ui, forwarder, observer)
            .map_err(|error| error.map_frame(HostProjectionBindingError::Frame))
    }
}

#[cfg(feature = "storybook-artifacts")]
impl<Provider> HostProjectionBinding<Provider>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
{
    /// provider同期後に入力前観測を渡し、artifact付きclosed frameを返します。
    pub fn show_write_artifact_with_before_input_observer<Forwarder, Observer, ObserverError>(
        &mut self,
        ui: &mut Ui,
        output_dir: &std::path::Path,
        stage_id: &str,
        forwarder: &mut Forwarder,
        observer: Observer,
    ) -> crate::HostProjectionArtifactBeforeInputResult<
        Provider::Error,
        Forwarder::Error,
        ObserverError,
    >
    where
        Forwarder: KucRootEventBatchForwarder,
        Observer: FnOnce(KucUiSelectionObservation) -> Result<(), ObserverError>,
    {
        let lease = self
            .provider
            .synchronize_lease()
            .map_err(HostProjectionBindingError::Provider)
            .map_err(BeforeInputError::Frame)?;
        self.binding
            .show_write_artifact_with_before_input_observer(
                lease, ui, output_dir, stage_id, forwarder, observer,
            )
            .map_err(|error| error.map_frame(HostProjectionBindingError::Frame))
    }
}
