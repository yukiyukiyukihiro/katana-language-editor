use super::super::{TestResult, support};
use super::stage_identity::{Session, debug_error, draw_at};
use crate::root_runtime::StorybookGenericRootForwarder;
use katana_language_editor_egui::EguiTextCommandSurfaceEditor;
use katana_ui_core::egui::text_command_surface::KucUiSelectionRestoreError;
use kle_storybook_host::test_support::HistoryFaultFixture;
use kle_storybook_host::{
    FunctionalEditorHost, HistoryRestoreExecutionError, HostError, LeaseProvider,
    StandaloneHistoryError,
};

const SEED_TIME: f64 = 10.0;
const EDIT_TIME: f64 = 11.0;
const UNDO_TIME: f64 = 11.1;

#[test]
fn real_foreign_restore_and_exhausted_rollback_preserve_both_causes() -> TestResult {
    let (host, editor, context) = super::super::fixture()?;
    let mut root = Session::retained(*editor);
    seed_foreign(&host)?;
    stage(
        &host,
        &mut root,
        &context,
        EDIT_TIME,
        vec![egui::Event::Text("a".into())],
    )??;
    let before = host.state();
    assert_eq!(before.text, "a");
    let fixture = HistoryFaultFixture::prepare_terminal_rollback_overflow(&host)?;
    let mut terminal = vec![egui::Event::Text("b".into())];
    terminal.extend(key(egui::Key::Z));
    let result = stage(&host, &mut root, &context, UNDO_TIME, terminal)?;
    assert_double_failure(result)?;
    assert_eq!(host.state(), before);
    assert_eq!(fixture.latest_projection_revision()?, u64::MAX);
    Ok(())
}

fn seed_foreign(host: &FunctionalEditorHost) -> TestResult {
    let mut foreign =
        EguiTextCommandSurfaceEditor::new(LeaseProvider::new(host.clone())).map_err(debug_error)?;
    let foreign = support::capture_full_selection(&support::context(), &mut foreign, host)?;
    host.observe_history_before(
        SEED_TIME,
        host.history_binding(host.history_document_id()),
        foreign,
    )?;
    Ok(())
}

fn assert_double_failure(
    result: Result<katana_language_editor_egui::ForwardedObservedKucFrame, StandaloneHistoryError>,
) -> TestResult {
    let Err(StandaloneHistoryError::Restore(HistoryRestoreExecutionError::TerminalRollback {
        source,
        rollback,
    })) = result
    else {
        return Err("expected typed candidate and rollback errors".into());
    };
    assert!(matches!(
        *source,
        HistoryRestoreExecutionError::Restore(KucUiSelectionRestoreError::DifferentRoot)
    ));
    assert!(matches!(
        *rollback,
        HistoryRestoreExecutionError::Host(HostError::RevisionOverflow)
    ));
    Ok(())
}

fn stage(
    host: &FunctionalEditorHost,
    root: &mut Session,
    context: &egui::Context,
    time: f64,
    events: Vec<egui::Event>,
) -> TestResult<
    Result<katana_language_editor_egui::ForwardedObservedKucFrame, StandaloneHistoryError>,
> {
    let (scope, projection) =
        host.begin_standalone_input(root.begin_session().map_err(debug_error)?)?;
    root.synchronize_stage(projection).map_err(debug_error)?;
    let pending = draw_at(root, context, time, events)?;
    let mut dispatch = StorybookGenericRootForwarder::default();
    let input = root.bind(pending, &mut dispatch).map_err(debug_error)?;
    let forwarded = scope.forward(input).map_err(debug_error)?;
    assert!(forwarded.receipt().consumed_once());
    dispatch.into_evidence().map_err(debug_error)?;
    Ok(forwarded.complete().map(|(_, frame)| frame))
}

fn key(key: egui::Key) -> Vec<egui::Event> {
    [true, false]
        .into_iter()
        .map(|pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        })
        .collect()
}
