use super::{KucRootBinding, KucRootBindingError, KucRootBindingReceipt, binding_receipt};
use crate::before_input::{ArtifactBeforeInputResult, BeforeInputError};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfaceHostRootFrame, KucRootEventBatchForwarder, KucUiSelectionObservation,
};
use katana_ui_core::egui::{OpaqueRootArtifactReceipt, OpaqueRootArtifactReceiptWriter};
use std::path::Path;

type WrittenFrameResult<ForwarderError> = Result<
    (
        EguiTextCommandSurfaceHostRootFrame,
        OpaqueRootArtifactReceipt,
        KucRootBindingReceipt,
    ),
    KucRootBindingError<ForwarderError>,
>;

impl KucRootBinding {
    /// lease同期後、描画前の観測を渡し、成功時にartifact出力と一回転送を行います。
    pub fn show_write_artifact_with_before_input_observer<Forwarder, Observer, ObserverError>(
        &mut self,
        lease: EguiTextCommandSurfaceHostProjectionLease,
        ui: &mut egui::Ui,
        output_dir: &Path,
        stage_id: &str,
        forwarder: &mut Forwarder,
        observer: Observer,
    ) -> ArtifactBeforeInputResult<KucRootBindingError<Forwarder::Error>, ObserverError>
    where
        Forwarder: KucRootEventBatchForwarder,
        Observer: FnOnce(KucUiSelectionObservation) -> Result<(), ObserverError>,
    {
        self.show_synchronized_artifact_observed(
            lease,
            ui,
            output_dir,
            stage_id,
            forwarder,
            |root| observer(root.ui_selection_before_input()),
        )
    }

    pub fn show_write_artifact_and_forward_once<Forwarder>(
        &mut self,
        lease: EguiTextCommandSurfaceHostProjectionLease,
        ui: &mut egui::Ui,
        output_dir: &Path,
        stage_id: &str,
        forwarder: &mut Forwarder,
    ) -> Result<
        (OpaqueRootArtifactReceipt, KucRootBindingReceipt),
        KucRootBindingError<Forwarder::Error>,
    >
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        self.show_synchronized_artifact_observed(lease, ui, output_dir, stage_id, forwarder, |_| {
            Ok::<_, std::convert::Infallible>(())
        })
        .map(|(_, artifact, receipt)| (artifact, receipt))
        .map_err(BeforeInputError::into_frame)
    }

    pub fn show_current_write_artifact_and_forward_once<Forwarder>(
        &mut self,
        ui: &mut egui::Ui,
        output_dir: &Path,
        stage_id: &str,
        forwarder: &mut Forwarder,
    ) -> Result<
        (OpaqueRootArtifactReceipt, KucRootBindingReceipt),
        KucRootBindingError<Forwarder::Error>,
    >
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        self.write_current_artifact_and_forward_once(ui, output_dir, stage_id, forwarder)
            .map(|(_, artifact, receipt)| (artifact, receipt))
    }

    pub fn show_current_write_artifact_with_opaque_frame<Forwarder, Callback>(
        &mut self,
        ui: &mut egui::Ui,
        output_dir: &Path,
        stage_id: &str,
        forwarder: &mut Forwarder,
        callback: Callback,
    ) -> Result<
        (OpaqueRootArtifactReceipt, KucRootBindingReceipt),
        KucRootBindingError<Forwarder::Error>,
    >
    where
        Forwarder: KucRootEventBatchForwarder,
        Callback: FnOnce(&katana_ui_core::egui::text_command_surface::KucInteractionLocator),
    {
        let (frame, artifact, receipt) =
            self.write_current_artifact_and_forward_once(ui, output_dir, stage_id, forwarder)?;
        callback(frame.interaction_locator());
        Ok((artifact, receipt))
    }

    pub fn show_write_artifact_with_opaque_frame<Forwarder, Callback>(
        &mut self,
        lease: EguiTextCommandSurfaceHostProjectionLease,
        ui: &mut egui::Ui,
        output_dir: &Path,
        stage_id: &str,
        forwarder: &mut Forwarder,
        callback: Callback,
    ) -> Result<
        (OpaqueRootArtifactReceipt, KucRootBindingReceipt),
        KucRootBindingError<Forwarder::Error>,
    >
    where
        Forwarder: KucRootEventBatchForwarder,
        Callback: FnOnce(&katana_ui_core::egui::text_command_surface::KucInteractionLocator),
    {
        let (frame, artifact, receipt) = self
            .show_synchronized_artifact_observed(lease, ui, output_dir, stage_id, forwarder, |_| {
                Ok::<_, std::convert::Infallible>(())
            })
            .map_err(BeforeInputError::into_frame)?;
        callback(frame.interaction_locator());
        Ok((artifact, receipt))
    }

    fn show_synchronized_artifact_observed<Forwarder, Observer, ObserverError>(
        &mut self,
        lease: EguiTextCommandSurfaceHostProjectionLease,
        ui: &mut egui::Ui,
        output_dir: &Path,
        stage_id: &str,
        forwarder: &mut Forwarder,
        observer: Observer,
    ) -> ArtifactBeforeInputResult<KucRootBindingError<Forwarder::Error>, ObserverError>
    where
        Forwarder: KucRootEventBatchForwarder,
        Observer: FnOnce(&EguiTextCommandSurfaceHostRoot) -> Result<(), ObserverError>,
    {
        self.root
            .synchronize_with_lease(lease)
            .map_err(KucRootBindingError::Synchronize)
            .map_err(BeforeInputError::Frame)?;
        observer(&self.root).map_err(BeforeInputError::Observer)?;
        self.write_current_artifact_and_forward_once(ui, output_dir, stage_id, forwarder)
            .map_err(BeforeInputError::Frame)
    }

    fn write_current_artifact_and_forward_once<Forwarder>(
        &mut self,
        ui: &mut egui::Ui,
        output_dir: &Path,
        stage_id: &str,
        forwarder: &mut Forwarder,
    ) -> WrittenFrameResult<Forwarder::Error>
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        let frame = self.root.show(ui).map_err(KucRootBindingError::Render)?;
        let artifact = write_artifact(&frame, output_dir, stage_id)?;
        let forwarding = frame
            .forward_events_once(forwarder)
            .map_err(KucRootBindingError::Forward)?;
        let receipt = binding_receipt(frame.record(), forwarding);
        Ok((frame, artifact, receipt))
    }
}

fn write_artifact<ForwarderError>(
    frame: &katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    output_dir: &Path,
    stage_id: &str,
) -> Result<OpaqueRootArtifactReceipt, KucRootBindingError<ForwarderError>> {
    OpaqueRootArtifactReceiptWriter::new()
        .write(frame, output_dir, stage_id)
        .map_err(KucRootBindingError::Artifact)
}
