#![cfg(test)]

use super::*;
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
#[path = "history_frame_observation/raw_observation.rs"]
mod raw_observation;
#[path = "history_frame_observation/standalone.rs"]
mod standalone;
use checks::{verify_after, verify_before, verify_host};
pub(super) use document::snapshot;
pub(super) use raw_observation::observe;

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

type SelectionFixture = (
    FunctionalEditorHost,
    Box<EguiTextCommandSurfaceEditor<LeaseProvider>>,
    egui::Context,
);

pub(super) fn fixture() -> TestResult<SelectionFixture> {
    let host = FunctionalEditorHost::with_document(SEED, false)?;
    let mut editor = Box::new(
        LeaseProvider::new(host.clone())
            .editor()
            .map_err(|error| std::io::Error::other(format!("{error:?}")))?,
    );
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
    let (host, mut storybook, context) = standalone::fixture()?;
    let (pass, observations) = standalone::observe(
        &context,
        &mut storybook,
        &host,
        input(FIRST_TIME, vec![egui::Event::Text("a".into())]),
        false,
    )?;
    assert_eq!(observations.len(), 1);
    assert_eq!(pass.before_text, SEED);
    verify_before(&pass, KucUiSelectionAvailability::FocusedEditable);
    verify_after(&pass, "a");
    verify_host(&pass, &host, "a");
    assert_eq!(pass.input_selection, host.state().selection);
    Ok(())
}

#[test]
fn discarded_pass_is_not_committed_and_input_is_applied_once() -> TestResult {
    let (host, mut storybook, context) = standalone::fixture()?;
    let max_passes = NonZeroUsize::new(DISCARD_PASSES).ok_or("invalid pass count")?;
    context.options_mut(|options| options.max_passes = max_passes);
    let revision = host.state().revision;
    let (pass, observations) = standalone::observe(
        &context,
        &mut storybook,
        &host,
        input(FIRST_TIME, vec![egui::Event::Text("a".into())]),
        true,
    )?;
    assert_eq!(observations.len(), DISCARD_PASSES);
    assert_eq!(pass.before_text, SEED);
    verify_discarded(&observations[0]);
    verify_before(&pass, KucUiSelectionAvailability::Hidden);
    verify_after(&pass, "a");
    verify_host(&pass, &host, "a");
    assert_eq!(pass.input_selection, host.state().selection);
    assert_eq!(host.state().revision, revision + 1);
    Ok(())
}

fn verify_discarded(discarded: &standalone::Observation) {
    assert_eq!(discarded.before.phase(), KucUiSelectionPhase::BeforeInput);
    assert_eq!(
        discarded.before.availability(),
        KucUiSelectionAvailability::FocusedEditable
    );
    assert!(discarded.before.snapshot().is_some());
    assert_eq!(
        discarded.after.availability(),
        KucUiSelectionAvailability::Provisional
    );
    assert!(discarded.after.snapshot().is_none());
}
