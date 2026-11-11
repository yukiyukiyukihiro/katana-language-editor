#![cfg(test)]

use super::*;
use kle_storybook_host::HistoryTransitionError;

#[path = "atomic_staging/discarded.rs"]
mod discarded;
#[path = "atomic_staging/idle_guard.rs"]
mod idle_guard;
#[path = "atomic_staging/provider_boundary.rs"]
mod provider_boundary;
#[path = "atomic_staging/render.rs"]
mod render;

#[test]
fn staged_real_input_commits_observed_history_only_after_context_completion() -> TestResult {
    let mut fixture = Fixture::new()?;
    render::input(&mut fixture, FIRST, "a")?.consume()?;
    render::input(&mut fixture, RAPID, "b")?.consume()?;
    let state = fixture.host.state();
    assert_eq!(state.text, "ab");
    assert_eq!((state.undo_len, state.redo_len), (1, 0));
    assert!(state.dirty);
    fixture.original_disk()
}

#[test]
fn staged_foreign_history_binding_refuses_source_and_history_commit() -> TestResult {
    let mut fixture = Fixture::new()?;
    let before = fixture.host.state();
    let mut binding = fixture.binding;
    binding.document = "7f381df7-993a-4802-8a45-88976ae29669".parse()?;
    let capture = render::input_with_observation(&mut fixture, FIRST, "a", FIRST, binding)?;
    let log = fixture.provider.effect_log()?;
    log.drain();
    assert!(capture.consume().is_err());
    assert_binding_fault(&log.drain());
    assert_eq!(fixture.host.state(), before);
    assert_eq!(
        fixture
            .host
            .history_next_stable_observation_time(fixture.binding)?,
        None
    );
    fixture.original_disk()
}

fn assert_binding_fault(outcomes: &[WorkspaceEffectOutcome]) {
    assert!(matches!(
        outcomes,
        [WorkspaceEffectOutcome::Fault(
            WorkspaceProjectionError::Host(HostError::History(
                HistoryTransitionError::BindingMismatch
            ))
        )]
    ));
}

#[test]
fn staged_invalid_observation_time_refuses_candidate_without_partial_history() -> TestResult {
    let mut fixture = Fixture::new()?;
    let before = fixture.host.state();
    let binding = fixture.binding;
    let capture = render::input_with_observation(&mut fixture, FIRST, "a", f64::NAN, binding)?;
    let log = fixture.provider.effect_log()?;
    log.drain();
    assert!(capture.consume().is_err());
    assert!(matches!(
        log.drain().as_slice(),
        [WorkspaceEffectOutcome::Fault(
            WorkspaceProjectionError::Host(HostError::History(HistoryTransitionError::Time(
                katana_language_editor::editing::HistoryTimeError::InvalidTime
            )))
        )]
    ));
    assert_eq!(fixture.host.state(), before);
    assert_eq!(
        fixture
            .host
            .history_next_stable_observation_time(fixture.binding)?,
        None
    );
    fixture.original_disk()
}

#[test]
fn staged_old_projection_is_rejected_before_observed_history_migration() -> TestResult {
    let mut fixture = Fixture::new()?;
    let before = fixture.host.state();
    let capture = render::input(&mut fixture, FIRST, "a")?;
    let _replacement =
        EguiTextCommandSurfaceEditor::new(fixture.provider.clone()).map_err(fixture::error)?;
    let log = fixture.provider.effect_log()?;
    log.drain();
    assert!(capture.consume().is_err());
    assert!(matches!(
        log.drain().as_slice(),
        [WorkspaceEffectOutcome::Rejected(
            kle_storybook_host::WorkspaceRejection::OldProjection
        )]
    ));
    assert_eq!(fixture.host.state(), before);
    assert_eq!(
        fixture
            .host
            .history_next_stable_observation_time(fixture.binding)?,
        None
    );
    fixture.original_disk()
}

#[test]
fn staged_pending_raw_input_is_not_overwritten_by_a_candidate() -> TestResult {
    let mut fixture = Fixture::new()?;
    let before = fixture.host.state();
    let capture = render::input(&mut fixture, FIRST, "a")?;
    fixture.host.begin_history_input_document()?;
    let log = fixture.provider.effect_log()?;
    log.drain();
    assert!(capture.consume().is_err());
    assert!(matches!(
        log.drain().as_slice(),
        [WorkspaceEffectOutcome::Fault(
            WorkspaceProjectionError::Host(HostError::PendingHistoryInput)
        )]
    ));
    assert_eq!(fixture.host.state(), before);
    assert!(fixture.host.take_history_input_document()?.is_some());
    assert_eq!(
        fixture
            .host
            .history_next_stable_observation_time(fixture.binding)?,
        None
    );
    fixture.original_disk()
}

#[test]
fn discarded_history_observation_cannot_authorize_the_final_staged_effect() -> TestResult {
    let mut fixture = Fixture::new()?;
    let before = fixture.host.state();
    let capture = discarded::input(&mut fixture)?;
    let log = fixture.provider.effect_log()?;
    log.drain();
    assert!(matches!(
        capture.consume(),
        Err(kle_storybook_host::ObservedFrameError::InvalidObservation)
    ));
    let outcomes = log.drain();
    assert!(
        !outcomes.is_empty(),
        "actual discarded input must be rejected"
    );
    assert!(outcomes.iter().all(|outcome| matches!(
        outcome,
        WorkspaceEffectOutcome::Rejected(kle_storybook_host::WorkspaceRejection::StagedFrameClosed)
    )));
    assert_eq!(fixture.host.state(), before);
    assert_eq!(
        fixture
            .host
            .history_next_stable_observation_time(fixture.binding)?,
        None
    );
    fixture.original_disk()
}
