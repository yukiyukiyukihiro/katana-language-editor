use crate::root_runtime::{StorybookForwardError, StorybookGenericRootForwarder};
use katana_language_editor::HostProjectionProvider;
use katana_language_editor_egui::{EditorArtifactBeforeInputResult, EguiTextCommandSurfaceEditor};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, KucUiSelectionObservation,
};
use std::path::Path;

pub(super) struct Pass<ProviderError> {
    pub stage_id: String,
    pub result: EditorArtifactBeforeInputResult<ProviderError, StorybookForwardError, &'static str>,
    pub dispatched: bool,
}

pub(super) fn run<Provider, Observer>(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<Provider>,
    directory: &Path,
    prefix: &str,
    input: egui::RawInput,
    observer: &mut Observer,
) -> Vec<Pass<Provider::Error>>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
    Observer: FnMut(KucUiSelectionObservation) -> Result<(), &'static str>,
{
    let mut passes = Vec::new();
    let output = context.run_ui(input, |ui| {
        record_passes(ui, editor, directory, prefix, observer, &mut passes)
    });
    assert_eq!(passes.len(), output.platform_output.num_completed_passes);
    output.drop_without_applying_deltas();
    passes
}

fn record_passes<Provider, Observer>(
    ui: &mut egui::Ui,
    editor: &mut EguiTextCommandSurfaceEditor<Provider>,
    directory: &Path,
    prefix: &str,
    observer: &mut Observer,
    passes: &mut Vec<Pass<Provider::Error>>,
) where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
    Observer: FnMut(KucUiSelectionObservation) -> Result<(), &'static str>,
{
    let stage = format!("{prefix}-{}", passes.len());
    let mut forwarder = StorybookGenericRootForwarder::default();
    let result = editor.show_write_artifact_with_before_input_observer(
        ui,
        directory,
        &stage,
        &mut forwarder,
        &mut *observer,
    );
    passes.push(Pass {
        stage_id: stage,
        result,
        dispatched: forwarder.into_evidence().is_ok(),
    });
}
