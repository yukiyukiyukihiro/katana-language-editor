#![cfg(test)]

#[path = "notification_idle_remaining.rs"]
mod remaining;

use super::{TestResult, assert_state_unchanged, dirty_file_state};
use crate::{
    HistoryObservation,
    effects::{BatchOptions, ObservationMode},
    event_batch::EventBatch,
    host::{FunctionalEditorHost, HostError},
    projection::LeaseFactory,
    search_navigation::rendered_root_tests::support::render::render,
};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootFactory;
use katana_ui_core::{
    atom::TextAreaEvent,
    molecule::command_chrome::{
        CommandChromeSearchEvent, CommandChromeToolbarEvent::CommandActivated,
    },
    molecule::structured::{SearchControlStripEvent, SearchNavigationDirection},
    text_surface::{TextSurfaceClipboardOperation, TextSurfaceEvent, TextSurfaceHistoryOperation},
};
use uuid::Uuid;

const DOCUMENT_REJECTION_CASE_COUNT: usize = 5;

fn batch(text: Vec<TextSurfaceEvent>) -> EventBatch {
    EventBatch {
        text,
        toolbar: Vec::new(),
        search: Vec::new(),
    }
}

#[test]
fn notification_idle_revalidation_rejects_non_notification_batches() {
    assert!(
        super::PreparedBatch::validate_notification_idle_batch(&batch(vec![
            TextSurfaceEvent::FocusChanged(true),
        ]))
        .is_ok()
    );

    let mut cases = rejected_document_batches()
        .into_iter()
        .chain([toolbar_batch(), search_batch()]);
    assert!(cases.all(|batch| matches!(
        super::PreparedBatch::validate_notification_idle_batch(&batch),
        Err(HostError::UnsupportedEvent)
    )));
}

fn rejected_document_batches() -> [EventBatch; DOCUMENT_REJECTION_CASE_COUNT] {
    [
        batch(Vec::new()),
        batch(vec![TextSurfaceEvent::SelectionChanged {
            selection_start: 0,
            selection_end: 0,
        }]),
        batch(vec![TextSurfaceEvent::TextArea(TextAreaEvent::Change(
            "edit".into(),
        ))]),
        batch(vec![TextSurfaceEvent::HistoryRequested(
            TextSurfaceHistoryOperation::Undo,
        )]),
        batch(vec![TextSurfaceEvent::ClipboardRequested {
            operation: TextSurfaceClipboardOperation::Paste,
            selection_start: 0,
            selection_end: 0,
        }]),
    ]
}

fn toolbar_batch() -> EventBatch {
    let mut batch = batch(vec![TextSurfaceEvent::FocusChanged(true)]);
    batch.toolbar.push(CommandActivated {
        action_id: "undo".into(),
    });
    batch
}

fn search_batch() -> EventBatch {
    let mut batch = batch(vec![TextSurfaceEvent::FocusChanged(true)]);
    batch.search.push(CommandChromeSearchEvent::Strip {
        event: SearchControlStripEvent::SearchNavigationRequested {
            direction: SearchNavigationDirection::Next,
        },
    });
    batch
}

#[test]
fn prepared_notification_idle_rejects_forged_batches_before_candidate_mutation() -> TestResult {
    let (_directory, _path, state) = dirty_file_state()?;
    let before = state.clone();
    for batch in [
        batch(vec![TextSurfaceEvent::TextArea(TextAreaEvent::Change(
            "edit".into(),
        ))]),
        batch(vec![TextSurfaceEvent::SelectionChanged {
            selection_start: 0,
            selection_end: 0,
        }]),
    ] {
        let result = super::PreparedBatch::prepare_observed(
            &state,
            batch,
            None,
            super::SessionCandidate::Standalone,
            notification_idle_options(malformed_observation()?),
        );
        assert!(matches!(result, Err(HostError::UnsupportedEvent)));
        assert_state_unchanged(&state, &before);
    }
    Ok(())
}

#[test]
fn prepared_notification_idle_rejects_malformed_frame_without_live_mutation() -> TestResult {
    let (_directory, _path, state) = dirty_file_state()?;
    let before = state.clone();
    let result = super::PreparedBatch::prepare_observed(
        &state,
        batch(vec![TextSurfaceEvent::FocusChanged(true)]),
        None,
        super::SessionCandidate::Standalone,
        notification_idle_options(malformed_observation()?),
    );
    assert!(matches!(result, Err(HostError::InvalidHistoryObservation)));
    assert_state_unchanged(&state, &before);
    Ok(())
}

#[test]
fn prepared_notification_idle_accepts_valid_empty_idle_frame_without_mutating_state() -> TestResult
{
    let (_directory, _path, state) = dirty_file_state()?;
    let before = state.clone();
    let observation = idle_observation()?;
    assert!(matches!(observation.idle_snapshots()?, (None, None)));
    let prepared = super::PreparedBatch::prepare_observed(
        &state,
        batch(vec![TextSurfaceEvent::FocusChanged(true)]),
        None,
        super::SessionCandidate::Standalone,
        notification_idle_options(observation),
    )?;
    drop(prepared);
    assert_state_unchanged(&state, &before);
    Ok(())
}

fn notification_idle_options(observation: HistoryObservation) -> BatchOptions {
    BatchOptions::for_ui_root(None, ObservationMode::notification_idle(observation))
}

fn malformed_observation() -> TestResult<HistoryObservation> {
    let host = FunctionalEditorHost::new()?;
    let root = retained_root(&host)?;
    let before = root.ui_selection_before_input();
    Ok(HistoryObservation::new(
        1.0,
        host.history_binding(Uuid::new_v4()),
        before.clone(),
        before,
    ))
}

fn idle_observation() -> TestResult<HistoryObservation> {
    let host = FunctionalEditorHost::new()?;
    idle_observation_for(&host)
}

fn idle_observation_for(host: &FunctionalEditorHost) -> TestResult<HistoryObservation> {
    let mut root = retained_root(host)?;
    let context = egui::Context::default();
    let before = root.ui_selection_before_input();
    let (frame, output) = render(&context, &mut root, Vec::new())?;
    output.drop_without_applying_deltas();
    let after = frame.ui_selection_after_input().clone();
    Ok(HistoryObservation::new(
        1.0,
        host.history_binding(Uuid::new_v4()),
        before,
        after,
    ))
}

fn retained_root(
    host: &FunctionalEditorHost,
) -> TestResult<katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot> {
    let projection_host = host.clone();
    let lease = LeaseFactory::new(&projection_host)
        .issue(projection_host.allocate_projection_revision()?)?;
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .map_err(|error| format!("retain KUC root: {error:?}").into())
}
