#![cfg(test)]

use super::*;
use crate::root_runtime::StorybookGenericRootForwarder;
use kle_storybook_host::{ObservedShowError, ObservedShowObserverError, StagedDocumentFrame};

#[test]
fn another_real_provider_cannot_supply_an_observed_staged_frame() -> TestResult {
    let source = Fixture::new()?;
    let mut other = Fixture::new()?;
    let source_before = source.host.state();
    let other_before = other.host.state();
    let context = source.context.clone();
    let mut pending = Some(source.provider.begin_staged_document_frame()?);
    let mut results = Vec::new();
    let output = context.run_ui(render::raw_input(FIRST, "a"), |ui| {
        results.push(refuse_provider(
            pending.take(),
            source.binding,
            &mut other.editor,
            ui,
        ));
    });
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    crate::test_support_frame_results::finish(results, completed).map_err(fixture::error)?;
    assert_eq!(source.host.state(), source_before);
    assert_eq!(other.host.state(), other_before);
    source.original_disk()?;
    other.original_disk()
}

fn refuse_provider(
    pending: Option<StagedDocumentFrame>,
    binding: kle_storybook_host::HistoryBinding,
    editor: &mut EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>,
    ui: &mut egui::Ui,
) -> Result<(), String> {
    let pending = pending.ok_or("unexpected repeated provider-boundary pass")?;
    let mut forwarder = StorybookGenericRootForwarder::default();
    let draw = editor.prepare_observed_frame(ui, &mut forwarder);
    let result = pending.show_observed(FIRST, binding, draw);
    match result {
        Err(ObservedShowError::Port(katana_language_editor_egui::BeforeInputError::Observer(
            ObservedShowObserverError::WrongProvider,
        ))) => Ok(()),
        Ok(_) => Err("another provider unexpectedly authorized the staging frame".into()),
        Err(error) => Err(format!("unexpected provider rejection: {error:?}")),
    }
}
