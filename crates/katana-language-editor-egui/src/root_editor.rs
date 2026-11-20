use crate::KucRootBindingReceipt;
use crate::host_projection_provider::{
    HostProjectionBinding, HostProjectionBindingError, HostProjectionProvider,
};
use egui::Ui;
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease;
use katana_ui_core::egui::text_command_surface::KucInteractionLocator;
use katana_ui_core::egui::text_command_surface::KucRootEventBatchForwarder;

#[path = "root_editor/before_input.rs"]
mod before_input;
#[path = "input_stage.rs"]
pub(crate) mod input_stage;
#[path = "root_editor/prepared_frame.rs"]
mod prepared_frame;
#[path = "root_editor/selection_dialog.rs"]
mod selection_dialog;
#[path = "root_editor/ui_selection.rs"]
mod ui_selection;
mod unforwarded;

/// Public egui entry point for the opaque KUC root frame runtime.
///
/// ```compile_fail
/// use katana_language_editor::{HostProjectionProvider, HostProjectionProviderError};
/// use katana_language_editor_egui::EguiTextCommandSurfaceEditor;
///
/// struct WrongLease;
/// struct Provider;
///
/// impl HostProjectionProvider for Provider {
///     type Lease = WrongLease;
///     type Error = ();
///
///     fn retain_lease(&mut self) -> Result<Self::Lease, HostProjectionProviderError<Self::Error>> {
///         Ok(WrongLease)
///     }
///
///     fn synchronize_lease(
///         &mut self,
///     ) -> Result<Self::Lease, HostProjectionProviderError<Self::Error>> {
///         Ok(WrongLease)
///     }
/// }
///
/// let _ = EguiTextCommandSurfaceEditor::new(Provider);
/// ```
pub struct EguiTextCommandSurfaceEditor<Provider> {
    binding: HostProjectionBinding<Provider>,
}

pub use prepared_frame::PreparedEditorFrame;

#[derive(Debug)]
pub enum EguiTextCommandSurfaceEditorError<ProviderError, ForwarderError> {
    Binding(HostProjectionBindingError<ProviderError, ForwarderError>),
}
pub type EguiTextCommandSurfaceEditorResult<ProviderError, ForwarderError> =
    Result<KucRootBindingReceipt, EguiTextCommandSurfaceEditorError<ProviderError, ForwarderError>>;
pub type EguiTextCommandSurfaceEditorClosedFrameResult<ProviderError, ForwarderError> = Result<
    (
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
        KucRootBindingReceipt,
    ),
    EguiTextCommandSurfaceEditorError<ProviderError, ForwarderError>,
>;

#[cfg(feature = "storybook-artifacts")]
pub type EguiTextCommandSurfaceEditorArtifactResult<ProviderError, ForwarderError> = Result<
    (
        katana_ui_core::egui::OpaqueRootArtifactReceipt,
        KucRootBindingReceipt,
    ),
    EguiTextCommandSurfaceEditorError<ProviderError, ForwarderError>,
>;

impl<Provider> EguiTextCommandSurfaceEditor<Provider>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
{
    pub fn new(
        provider: Provider,
    ) -> Result<Self, EguiTextCommandSurfaceEditorError<Provider::Error, std::convert::Infallible>>
    {
        let binding = HostProjectionBinding::new(provider)
            .map_err(EguiTextCommandSurfaceEditorError::Binding)?;
        Ok(Self { binding })
    }
    pub fn show<Forwarder>(
        &mut self,
        ui: &mut Ui,
        forwarder: &mut Forwarder,
    ) -> EguiTextCommandSurfaceEditorResult<Provider::Error, Forwarder::Error>
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        self.binding
            .show_and_forward_once(ui, forwarder)
            .map_err(EguiTextCommandSurfaceEditorError::Binding)
    }
    /// providerの再同期で状態を修復せず、現在のrootを描画・転送する。
    pub fn show_current_and_forward_once<Forwarder>(
        &mut self,
        ui: &mut Ui,
        forwarder: &mut Forwarder,
    ) -> EguiTextCommandSurfaceEditorResult<Provider::Error, Forwarder::Error>
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        self.binding
            .show_current_and_forward_once(ui, forwarder)
            .map_err(EguiTextCommandSurfaceEditorError::Binding)
    }

    pub fn show_with_opaque_frame<Forwarder, Callback>(
        &mut self,
        ui: &mut Ui,
        forwarder: &mut Forwarder,
        callback: Callback,
    ) -> EguiTextCommandSurfaceEditorResult<Provider::Error, Forwarder::Error>
    where
        Forwarder: KucRootEventBatchForwarder,
        Callback: FnOnce(&KucInteractionLocator),
    {
        self.binding
            .show_with_opaque_frame(ui, forwarder, callback)
            .map_err(EguiTextCommandSurfaceEditorError::Binding)
    }
    pub fn show_with_closed_frame<Forwarder>(
        &mut self,
        ui: &mut Ui,
        forwarder: &mut Forwarder,
    ) -> EguiTextCommandSurfaceEditorClosedFrameResult<Provider::Error, Forwarder::Error>
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        self.binding
            .show_with_closed_frame(ui, forwarder)
            .map_err(EguiTextCommandSurfaceEditorError::Binding)
    }
    #[cfg(feature = "storybook-artifacts")]
    /// provider同期後に入力前観測を渡し、artifact付きclosed frameを返します。
    pub fn show_write_artifact_with_before_input_observer<Forwarder, Observer, ObserverError>(
        &mut self,
        ui: &mut Ui,
        output_dir: &std::path::Path,
        stage_id: &str,
        forwarder: &mut Forwarder,
        observer: Observer,
    ) -> crate::EditorArtifactBeforeInputResult<Provider::Error, Forwarder::Error, ObserverError>
    where
        Forwarder: KucRootEventBatchForwarder,
        Observer: FnOnce(
            katana_ui_core::egui::text_command_surface::KucUiSelectionObservation,
        ) -> Result<(), ObserverError>,
    {
        self.binding
            .show_write_artifact_with_before_input_observer(
                ui, output_dir, stage_id, forwarder, observer,
            )
            .map_err(|error| error.map_frame(EguiTextCommandSurfaceEditorError::Binding))
    }

    #[cfg(feature = "storybook-artifacts")]
    pub fn show_write_artifact<Forwarder>(
        &mut self,
        ui: &mut Ui,
        output_dir: &std::path::Path,
        stage_id: &str,
        forwarder: &mut Forwarder,
    ) -> crate::EguiTextCommandSurfaceEditorArtifactResult<Provider::Error, Forwarder::Error>
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        self.binding
            .show_write_artifact_and_forward_once(ui, output_dir, stage_id, forwarder)
            .map_err(EguiTextCommandSurfaceEditorError::Binding)
    }
    #[cfg(feature = "storybook-artifacts")]
    pub fn show_write_artifact_with_opaque_frame<Forwarder, Callback>(
        &mut self,
        ui: &mut Ui,
        output_dir: &std::path::Path,
        stage_id: &str,
        forwarder: &mut Forwarder,
        callback: Callback,
    ) -> crate::EguiTextCommandSurfaceEditorArtifactResult<Provider::Error, Forwarder::Error>
    where
        Forwarder: KucRootEventBatchForwarder,
        Callback: FnOnce(&KucInteractionLocator),
    {
        self.binding
            .show_write_artifact_with_opaque_frame(ui, output_dir, stage_id, forwarder, callback)
            .map_err(EguiTextCommandSurfaceEditorError::Binding)
    }
}

#[cfg(test)]
#[path = "root_editor_tests.rs"]
mod tests;
