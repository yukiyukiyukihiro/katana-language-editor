use super::*;
use crate::root_runtime::StorybookGenericRootForwarder;
use katana_language_editor_egui::{BeforeInputError, EguiTextCommandSurfaceEditorError};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, KucUiSelectionObservation, KucUiSelectionPhase,
};

#[path = "before_input/restore.rs"]
mod restore;

type Editor = EguiTextCommandSurfaceEditor<LeaseProvider>;
type BeforeInputFailure<ProviderError> = BeforeInputError<
    EguiTextCommandSurfaceEditorError<ProviderError, crate::root_runtime::StorybookForwardError>,
    &'static str,
>;

#[test]
fn observer_runs_before_real_text_input_effects() -> TestResult {
    let host = FunctionalEditorHost::with_document("旧本文⭐️", false)?;
    let mut editor = LeaseProvider::new(host.clone())
        .editor()
        .map_err(debug_error)?;
    let context = context();
    let initial = support::capture_full_selection(&context, &mut editor, &host)?;
    let before = host.state();
    let mut observed = Vec::new();
    let input = egui::RawInput {
        events: vec![egui::Event::Text("新しい本文⭐️".into())],
        ..Default::default()
    };
    let frame = render_observed(&context, &mut editor, input, |observation| {
        assert_eq!(observation.phase(), KucUiSelectionPhase::BeforeInput);
        observed.push((host.state(), observation.snapshot().cloned()));
        Ok(())
    })?;
    let first = observed.first().ok_or("before observer was not called")?;
    assert_eq!(first.0, before);
    assert_eq!(first.1.as_ref(), Some(&initial));
    assert_eq!(host.state().text, "新しい本文⭐️");
    assert_eq!(host.state().revision, before.revision + 1);
    assert_eq!(
        frame.ui_selection_after_input().phase(),
        KucUiSelectionPhase::AfterInput
    );
    Ok(())
}

#[test]
fn observer_sees_synchronized_document_not_previous_projection() -> TestResult {
    let host = FunctionalEditorHost::with_document("before", false)?;
    let mut editor = LeaseProvider::new(host.clone())
        .editor()
        .map_err(debug_error)?;
    let context = context();
    let previous = capture(&context, &mut editor)?;
    interaction::click_floating_action(&context, &mut editor, "heading1")?;
    let before = host.state();
    assert_eq!(before.text, "# before");
    let mut observed = None;
    let frame = render_observed(
        &context,
        &mut editor,
        egui::RawInput::default(),
        |observation| {
            observed = Some(observation);
            Ok(())
        },
    )?;
    restore::restore_observed(
        &mut editor,
        &previous,
        &observed.ok_or("synchronized observer was not called")?,
        &frame,
    )?;
    assert_eq!(host.state(), before);
    restore::refocus_and_restore(&context, &mut editor, &host, &before)?;
    Ok(())
}

#[test]
fn observer_rejection_is_typed_and_prevents_forward_and_document_change() -> TestResult {
    let host = FunctionalEditorHost::with_document("unchanged⭐️", false)?;
    let mut editor = LeaseProvider::new(host.clone())
        .editor()
        .map_err(debug_error)?;
    let context = context();
    let snapshot = capture(&context, &mut editor)?;
    let before = host.state();
    let mut input = egui::RawInput {
        events: vec![egui::Event::Text("must not be applied".into())],
        ..Default::default()
    };
    support::set_viewport(&mut input);
    let mut results = Vec::new();
    let output = context.run_ui(input, |ui| {
        let mut forwarder = StorybookGenericRootForwarder::default();
        results
            .push(editor.show_with_before_input_observer(ui, &mut forwarder, |_| Err("rejected")));
        assert!(forwarder.into_evidence().is_err());
    });
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    assert_failed_passes(results, completed, assert_rejected)?;
    assert_eq!(host.state(), before);
    assert_eq!(
        editor.ui_selection_before_input().snapshot(),
        Some(&snapshot)
    );
    Ok(())
}

fn assert_rejected<ProviderError>(error: &BeforeInputFailure<ProviderError>) -> TestResult {
    assert!(matches!(error, BeforeInputError::Observer("rejected")));
    Ok(())
}

#[test]
fn provider_borrow_failure_precedes_observer_and_preserves_document() -> TestResult {
    let fixture = support::workspace_fixture()?;
    let owner = Rc::new(RefCell::new(fixture.owner));
    let mut editor =
        EguiTextCommandSurfaceEditor::new(WorkspaceLeaseProvider::new(Rc::clone(&owner)))
            .map_err(debug_error)?;
    let before = fixture.host.state();
    let mut calls = 0;
    let mut results = Vec::new();
    let guard = owner.borrow_mut();
    let mut input = egui::RawInput::default();
    support::set_viewport(&mut input);
    let output = context().run_ui(input, |ui| {
        results.push(editor.show_with_before_input_observer(
            ui,
            &mut StorybookGenericRootForwarder::default(),
            |_| {
                calls += 1;
                Ok::<(), &'static str>(())
            },
        ));
    });
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    assert_failed_passes(results, completed, assert_provider_borrow_error)?;
    drop(guard);
    assert_eq!(calls, 0);
    assert_eq!(fixture.host.state(), before);
    Ok(())
}

fn assert_provider_borrow_error(
    error: &BeforeInputFailure<kle_storybook_host::WorkspaceProjectionError>,
) -> TestResult {
    assert!(matches!(
        error,
        BeforeInputError::Frame(EguiTextCommandSurfaceEditorError::Binding(
            katana_language_editor_egui::HostProjectionBindingError::Provider(
                katana_language_editor::HostProjectionProviderError::Provider(
                    kle_storybook_host::WorkspaceProjectionError::OwnerBorrow
                )
            )
        ))
    ));
    Ok(())
}

fn render_observed(
    context: &egui::Context,
    editor: &mut Editor,
    mut input: egui::RawInput,
    mut observer: impl FnMut(KucUiSelectionObservation) -> Result<(), &'static str>,
) -> TestResult<EguiTextCommandSurfaceHostRootFrame> {
    support::set_viewport(&mut input);
    let mut results = Vec::new();
    let output = context.run_ui(input, |ui| {
        results.push(editor.show_with_before_input_observer(
            ui,
            &mut StorybookGenericRootForwarder::default(),
            &mut observer,
        ));
    });
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    let (frame, receipt) =
        crate::test_support_frame_results::finish(results, completed).map_err(debug_error)?;
    assert!(receipt.consumed_once());
    Ok(frame)
}

fn debug_error(error: impl std::fmt::Debug) -> std::io::Error {
    std::io::Error::other(format!("{error:?}"))
}
#[path = "before_input/failure_passes.rs"]
mod failure_passes;
use failure_passes::assert_failed_passes;
