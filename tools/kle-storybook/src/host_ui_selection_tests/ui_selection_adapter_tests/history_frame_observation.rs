#![cfg(test)]

use super::*;
use crate::root_runtime::StorybookGenericRootForwarder;
use katana_language_editor::editing::{ByteSelection, DocumentSnapshot};
use katana_ui_core::egui::text_command_surface::{
    KucUiSelectionAvailability, KucUiSelectionObservation, KucUiSelectionPhase,
};
use std::num::NonZeroUsize;

#[path = "history_frame_observation/checks.rs"]
mod checks;
#[path = "history_frame_observation/document.rs"]
mod document;
#[path = "history_frame_observation/ordering.rs"]
mod ordering;
use checks::{verify_after, verify_before, verify_host};
pub(super) use document::snapshot;

const SEED: &str = "seed";
const FIRST_TIME: f64 = 100.0;
const NEXT_TIME: f64 = 100.1;
const DISCARD_PASSES: usize = 2;

pub(super) struct Pass {
    pub(super) frame:
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    pub(super) before: KucUiSelectionObservation,
    pub(super) after: KucUiSelectionObservation,
    pub(super) before_document: DocumentSnapshot,
    pub(super) after_document: DocumentSnapshot,
    pub(super) input_document: kle_storybook_host::HistoryInputDocument,
    after_during_pass: KucUiSelectionAvailability,
    before_text: String,
    input_text: String,
    input_selection: ByteSelection,
    host_text: String,
}

fn capture_pass(
    editor: &mut EguiTextCommandSurfaceEditor<LeaseProvider>,
    host: &FunctionalEditorHost,
    ui: &mut egui::Ui,
) -> Result<Pass, String> {
    let mut before = None;
    let mut began = false;
    let mut forwarder = StorybookGenericRootForwarder::default();
    let result = editor.show_with_before_input_observer(ui, &mut forwarder, |observation| {
        host.begin_history_input_document()
            .map_err(|error| format!("begin: {error:?}"))?;
        began = true;
        before = Some((observation, snapshot(host)?));
        Ok::<(), String>(())
    });
    let taken = if began {
        host.take_history_input_document()
            .map_err(|error| format!("take: {error:?}"))
    } else {
        Ok(None)
    };
    let (frame, receipt) =
        result.map_err(|error| format!("frame: {error:?}; cleanup: {taken:?}"))?;
    verify_dispatch(host, receipt.consumed_once())?;
    let after = frame.ui_selection_after_input().clone();
    finish_pass(host, before, taken?, after, frame)
}

fn verify_dispatch(host: &FunctionalEditorHost, consumed: bool) -> Result<(), String> {
    if !consumed || host.last_effect_error().is_some() {
        return Err(format!(
            "dispatch/host effect: {:?}",
            host.last_effect_error()
        ));
    }
    Ok(())
}

fn finish_pass(
    host: &FunctionalEditorHost,
    before: Option<(KucUiSelectionObservation, DocumentSnapshot)>,
    document: Option<kle_storybook_host::HistoryInputDocument>,
    after: KucUiSelectionObservation,
    frame: katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
) -> Result<Pass, String> {
    let document = document.ok_or("input document missing")?;
    let (before, before_document) = before.ok_or("before observation missing")?;
    let after_document = snapshot(host)?;
    Ok(Pass {
        frame,
        before_text: before_document.text().to_owned(),
        before_document,
        before,
        after_during_pass: after.availability(),
        after,
        input_text: document.text().to_owned(),
        input_selection: document.selection(),
        input_document: document,
        host_text: after_document.text().to_owned(),
        after_document,
    })
}

pub(super) fn observe(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<LeaseProvider>,
    host: &FunctionalEditorHost,
    mut input: egui::RawInput,
    discard: bool,
) -> TestResult<Vec<Pass>> {
    support::set_viewport(&mut input);
    let mut results = Vec::new();
    let output = context.run_ui(input, |ui| {
        if discard && results.is_empty() {
            ui.ctx().request_discard("history observation regression");
        }
        results.push(capture_pass(editor, host, ui));
    });
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    let mut passes = Vec::new();
    let results = results
        .into_iter()
        .map(|result| result.map(|pass| passes.push(pass)))
        .collect();
    crate::test_support_frame_results::finish(results, completed)
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    Ok(passes)
}

pub(super) fn fixture() -> TestResult<(
    FunctionalEditorHost,
    EguiTextCommandSurfaceEditor<LeaseProvider>,
    egui::Context,
)> {
    let host = FunctionalEditorHost::with_document(SEED, false)?;
    let mut editor = LeaseProvider::new(host.clone())
        .editor()
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
    let context = context();
    support::capture_full_selection(&context, &mut editor, &host)?;
    Ok((host, editor, context))
}

pub(super) fn input(time: f64, events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        time: Some(time),
        events,
        ..Default::default()
    }
}

#[test]
fn final_pass_observes_real_input_and_commits_after_outer_pass() -> TestResult {
    let (host, mut editor, context) = fixture()?;
    let passes = observe(
        &context,
        &mut editor,
        &host,
        input(FIRST_TIME, vec![egui::Event::Text("a".into())]),
        false,
    )?;
    assert_eq!(passes.len(), 1);
    assert_eq!(passes[0].before_text, SEED);
    verify_before(&passes[0], KucUiSelectionAvailability::FocusedEditable);
    verify_after(&passes[0], "a");
    verify_host(&passes[0], &host, "a");
    assert_eq!(passes[0].input_selection, host.state().selection);
    Ok(())
}

#[test]
fn discarded_pass_is_not_committed_and_input_is_applied_once() -> TestResult {
    let (host, mut editor, context) = fixture()?;
    let max_passes = NonZeroUsize::new(DISCARD_PASSES).ok_or("invalid pass count")?;
    context.options_mut(|options| options.max_passes = max_passes);
    let revision = host.state().revision;
    let passes = observe(
        &context,
        &mut editor,
        &host,
        input(FIRST_TIME, vec![egui::Event::Text("a".into())]),
        true,
    )?;
    assert_eq!(passes.len(), DISCARD_PASSES);
    assert_eq!(passes[0].before_text, SEED);
    verify_before(&passes[0], KucUiSelectionAvailability::FocusedEditable);
    assert_eq!(
        passes[0].after.availability(),
        KucUiSelectionAvailability::Provisional
    );
    assert!(passes[0].after.snapshot().is_none());
    verify_before(&passes[1], KucUiSelectionAvailability::Hidden);
    verify_after(&passes[1], "a");
    verify_host(&passes[1], &host, "a");
    assert_eq!(passes[1].input_selection, host.state().selection);
    assert_eq!(host.state().revision, revision + 1);
    Ok(())
}
