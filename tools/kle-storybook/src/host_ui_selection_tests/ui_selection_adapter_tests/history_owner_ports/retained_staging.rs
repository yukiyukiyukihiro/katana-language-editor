use super::*;
use crate::root_runtime::StorybookGenericRootForwarder;
use katana_language_editor_egui::UnforwardedKucFrame;
use kle_storybook_host::{ObservedStagedDocumentFrame, StagedForwardError};

fn draw(fixture: &mut Fixture, time: f64, text: &str) -> TestResult<UnforwardedKucFrame> {
    draw_events(fixture, time, vec![egui::Event::Text(text.into())])
}

fn draw_events(
    fixture: &mut Fixture,
    time: f64,
    events: Vec<egui::Event>,
) -> TestResult<UnforwardedKucFrame> {
    fixture
        .editor
        .synchronize_projection()
        .map_err(fixture::error)?;
    let mut frames = Vec::new();
    let mut input = egui::RawInput {
        time: Some(time),
        events,
        ..Default::default()
    };
    support::set_viewport(&mut input);
    let output = fixture.context.run_ui(input, |ui| {
        frames.push(fixture.editor.show_current_unforwarded(ui));
    });
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    crate::test_support_frame_results::finish(frames, completed)
        .map_err(|error| fixture::error(error).into())
}

fn stage_events(
    fixture: &mut Fixture,
    time: f64,
    events: Vec<egui::Event>,
) -> TestResult<ObservedStagedDocumentFrame> {
    let staging = fixture.provider.begin_staged_document_frame()?;
    let pending = draw_events(fixture, time, events)?;
    staging
        .forward_observed(
            &mut fixture.editor,
            pending,
            &mut StorybookGenericRootForwarder::default(),
            time,
        )
        .map_err(|error| fixture::error(error).into())
}

#[test]
fn retained_staging_executes_undo_redo_once_with_one_record_each() -> TestResult {
    let mut fixture = Fixture::new()?;
    let original = fixture.host.state();
    stage_events(&mut fixture, FIRST, vec![egui::Event::Text("a".into())])?.consume()?;
    let before = fixture.host.state();
    let log = fixture.provider.effect_log()?;
    log.drain();
    use katana_ui_core::text_surface::TextSurfaceHistoryOperation::{Redo, Undo};
    let undo = egui::Modifiers::COMMAND;
    let redo = undo | egui::Modifiers::SHIFT;
    for (time, modifiers, expected, target) in [
        (UNDO, undo, Undo, &original),
        (UNDO + 0.1, redo, Redo, &before),
    ] {
        let source = fixture.host.state();
        let events = crate::functional_run::FunctionalRunState::key(egui::Key::Z, modifiers);
        let observed = stage_events(&mut fixture, time, events)?;
        assert_eq!(observed.isolated_history_operation(), Some(expected));
        assert_eq!(fixture.host.state(), source);
        observed
            .restore_isolated_history(&mut fixture.editor)
            .map_err(fixture::error)?;
        let result = fixture.host.state();
        assert_eq!(result.text, target.text);
        assert_eq!(result.selection, target.selection);
        assert_one_applied(&log.drain());
    }
    fixture.original_disk()
}

fn assert_one_applied(records: &[WorkspaceEffectOutcome]) {
    assert!(matches!(records, [WorkspaceEffectOutcome::Applied]));
}

#[test]
fn retained_staging_does_not_route_mixed_text_and_undo_as_an_isolated_operation() -> TestResult {
    let mut fixture = Fixture::new()?;
    let before = fixture.host.state();
    let mut events = vec![egui::Event::Text("a".into())];
    events.extend(crate::functional_run::FunctionalRunState::key(
        egui::Key::Z,
        egui::Modifiers::COMMAND,
    ));
    let observed = stage_events(&mut fixture, FIRST, events)?;
    assert!(observed.receipt().consumed_once());
    assert!(observed.isolated_history_operation().is_none());
    assert!(
        observed
            .restore_isolated_history(&mut fixture.editor)
            .is_err()
    );
    assert_eq!(fixture.host.state(), before);
    fixture.original_disk()
}

#[test]
fn retained_staging_rejects_foreign_provider_before_forwarding() -> TestResult {
    let mut fixture = Fixture::new()?;
    let foreign = WorkspaceLeaseProvider::new(Rc::clone(&fixture.owner));
    let staging = foreign.begin_staged_document_frame()?;
    let original = fixture.host.state();
    let pending = draw(&mut fixture, FIRST, "a")?;
    let mut forwarder = StorybookGenericRootForwarder::default();
    assert!(matches!(
        staging.forward_observed(&mut fixture.editor, pending, &mut forwarder, FIRST),
        Err(StagedForwardError::WrongProvider)
    ));
    assert_eq!(fixture.host.state(), original);
    fixture.original_disk()
}

#[test]
fn retained_staging_commits_only_after_forwarding_and_explicit_consumption() -> TestResult {
    let mut fixture = Fixture::new()?;
    let original = fixture.host.state();
    let staging = fixture.provider.begin_staged_document_frame()?;
    let pending = draw(&mut fixture, FIRST, "a")?;
    assert_eq!(fixture.host.state(), original);
    let mut forwarder = StorybookGenericRootForwarder::default();
    let observed = staging
        .forward_observed(&mut fixture.editor, pending, &mut forwarder, FIRST)
        .map_err(fixture::error)?;
    assert_eq!(fixture.host.state(), original);
    observed.consume()?;
    assert_eq!(fixture.host.state().text, "a");
    assert_eq!(fixture.host.state().undo_len, 1);
    fixture.original_disk()
}

#[test]
fn retained_staging_rejects_queue_registered_after_drawing() -> TestResult {
    let mut fixture = Fixture::new()?;
    let original = fixture.host.state();
    let pending = draw(&mut fixture, FIRST, "a")?;
    let staging = fixture.provider.begin_staged_document_frame()?;
    let mut forwarder = StorybookGenericRootForwarder::default();
    assert!(matches!(
        staging.forward_observed(&mut fixture.editor, pending, &mut forwarder, FIRST),
        Err(StagedForwardError::WrongProvider)
    ));
    assert_eq!(fixture.host.state(), original);
    fixture.original_disk()
}

#[test]
fn retained_staging_coalesces_rapid_edits_and_restores_the_original_selection() -> TestResult {
    let mut fixture = Fixture::new()?;
    let original = fixture.host.state();
    for (time, text) in [(FIRST, "a"), (RAPID, "b")] {
        stage_events(&mut fixture, time, vec![egui::Event::Text(text.into())])?.consume()?;
    }
    assert_eq!(fixture.host.state().text, "ab");
    assert_eq!(fixture.host.state().undo_len, 1);
    let binding = fixture.checked_retained_binding()?;
    fixture
        .provider
        .restore_history_with_ui(false, binding, &mut *fixture.editor)
        .map_err(fixture::error)?;
    let restored = fixture.host.state();
    assert_eq!(restored.text, original.text);
    assert_eq!(restored.selection, original.selection);
    fixture.original_disk()
}
