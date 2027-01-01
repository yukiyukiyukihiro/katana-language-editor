use super::{KucRootBinding, KucRootBindingError};
use crate::before_input::{BeforeInputError, BeforeInputResult};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRoot,
    KucRootEventBatchForwarder, KucUiSelectionObservation,
};

impl KucRootBinding {
    pub fn show_with_before_input_observer<Forwarder, Observer, ObserverError>(
        &mut self,
        lease: EguiTextCommandSurfaceHostProjectionLease,
        ui: &mut egui::Ui,
        forwarder: &mut Forwarder,
        observer: Observer,
    ) -> BeforeInputResult<KucRootBindingError<Forwarder::Error>, ObserverError>
    where
        Forwarder: KucRootEventBatchForwarder,
        Observer: FnOnce(KucUiSelectionObservation) -> Result<(), ObserverError>,
    {
        self.show_synchronized_frame_observed(lease, ui, forwarder, |root| {
            observer(root.ui_selection_before_input())
        })
    }

    pub(super) fn show_synchronized_frame_observed<Forwarder, Observer, ObserverError>(
        &mut self,
        lease: EguiTextCommandSurfaceHostProjectionLease,
        ui: &mut egui::Ui,
        forwarder: &mut Forwarder,
        observer: Observer,
    ) -> BeforeInputResult<KucRootBindingError<Forwarder::Error>, ObserverError>
    where
        Forwarder: KucRootEventBatchForwarder,
        Observer: FnOnce(&EguiTextCommandSurfaceHostRoot) -> Result<(), ObserverError>,
    {
        self.root
            .synchronize_with_lease(lease)
            .map_err(KucRootBindingError::Synchronize)
            .map_err(BeforeInputError::Frame)?;
        observer(&self.root).map_err(BeforeInputError::Observer)?;
        self.show_frame(ui, forwarder)
            .map_err(BeforeInputError::Frame)
    }
}
