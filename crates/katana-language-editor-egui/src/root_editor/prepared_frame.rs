use super::EguiTextCommandSurfaceEditor;
use crate::before_input::EditorBeforeInputResult;
use crate::host_projection_provider::HostProjectionProvider;
use egui::Ui;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, KucRootEventBatchForwarder,
    KucUiSelectionObservation,
};

/// A single-use owned draw port borrowing its editor, egui UI, and event forwarder.
///
/// The borrow of the editor lasts until this value is consumed:
///
/// ```compile_fail
/// use katana_language_editor::HostProjectionProvider;
/// use katana_language_editor_egui::{EguiTextCommandSurfaceEditor, PreparedEditorFrame};
/// use katana_ui_core::egui::text_command_surface::{
///     EguiTextCommandSurfaceHostProjectionLease, KucRootEventBatchForwarder,
/// };
///
/// fn reborrow<P, F>(
///     editor: &mut EguiTextCommandSurfaceEditor<P>,
///     ui: &mut egui::Ui,
///     forwarder: &mut F,
/// ) where
///     P: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
///     F: KucRootEventBatchForwarder,
/// {
///     let frame: PreparedEditorFrame<'_, P, F> = editor.prepare_observed_frame(ui, forwarder);
///     let _other = editor.prepare_observed_frame(ui, forwarder);
///     drop(frame);
/// }
/// ```
///
/// A prepared draw port cannot be consumed more than once:
///
/// ```compile_fail
/// use katana_language_editor::HostProjectionProvider;
/// use katana_language_editor_egui::{EguiTextCommandSurfaceEditor, PreparedEditorFrame};
/// use katana_ui_core::egui::text_command_surface::{
///     EguiTextCommandSurfaceHostProjectionLease, KucRootEventBatchForwarder,
/// };
///
/// fn consume_twice<P, F>(
///     editor: &mut EguiTextCommandSurfaceEditor<P>,
///     ui: &mut egui::Ui,
///     forwarder: &mut F,
/// ) where
///     P: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
///     F: KucRootEventBatchForwarder,
/// {
///     let frame: PreparedEditorFrame<'_, P, F> = editor.prepare_observed_frame(ui, forwarder);
///     let observer = |_| Ok::<(), ()>(());
///     let _ = frame.show_with_before_input_observer(observer);
///     let _ = frame.show_with_before_input_observer(|_| Ok::<(), ()>(()));
/// }
/// ```
pub struct PreparedEditorFrame<'a, Provider, Forwarder> {
    editor: &'a mut EguiTextCommandSurfaceEditor<Provider>,
    ui: &'a mut Ui,
    forwarder: &'a mut Forwarder,
}

impl<Provider> EguiTextCommandSurfaceEditor<Provider>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
{
    pub fn prepare_observed_frame<'a, Forwarder>(
        &'a mut self,
        ui: &'a mut Ui,
        forwarder: &'a mut Forwarder,
    ) -> PreparedEditorFrame<'a, Provider, Forwarder>
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        PreparedEditorFrame {
            editor: self,
            ui,
            forwarder,
        }
    }
}

impl<Provider, Forwarder> PreparedEditorFrame<'_, Provider, Forwarder>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
    Forwarder: KucRootEventBatchForwarder,
{
    pub fn show_with_before_input_observer<Observer, ObserverError>(
        self,
        observer: Observer,
    ) -> EditorBeforeInputResult<Provider::Error, Forwarder::Error, ObserverError>
    where
        Observer: FnOnce(KucUiSelectionObservation) -> Result<(), ObserverError>,
    {
        self.editor
            .show_with_before_input_observer(self.ui, self.forwarder, observer)
    }
}
