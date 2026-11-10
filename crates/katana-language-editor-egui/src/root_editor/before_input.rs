use super::{EguiTextCommandSurfaceEditor, EguiTextCommandSurfaceEditorError};
use crate::before_input::EditorBeforeInputResult;
use crate::host_projection_provider::HostProjectionProvider;
use egui::Ui;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, KucRootEventBatchForwarder,
    KucUiSelectionObservation,
};

impl<Provider> EguiTextCommandSurfaceEditor<Provider>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
{
    pub fn show_with_before_input_observer<Forwarder, Observer, ObserverError>(
        &mut self,
        ui: &mut Ui,
        forwarder: &mut Forwarder,
        observer: Observer,
    ) -> EditorBeforeInputResult<Provider::Error, Forwarder::Error, ObserverError>
    where
        Forwarder: KucRootEventBatchForwarder,
        Observer: FnOnce(KucUiSelectionObservation) -> Result<(), ObserverError>,
    {
        self.binding
            .show_with_before_input_observer(ui, forwarder, observer)
            .map_err(|error| error.map_frame(EguiTextCommandSurfaceEditorError::Binding))
    }
}
