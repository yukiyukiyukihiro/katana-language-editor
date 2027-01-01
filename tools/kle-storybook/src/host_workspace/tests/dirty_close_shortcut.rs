use super::{Fixture, TestResult};
use crate::{
    functional_run::FunctionalRunState, host_types::StorybookHost,
    host_types_runtime::CapturedPasses,
};
use kle_storybook_host::{
    ActiveDocumentView, SelectionIntent, WorkspaceBulkClose, WorkspaceCloseOutcome,
    WorkspaceCloseRequest,
};

#[test]
fn dirty_close_shortcut_is_suppressed_until_cancelled() -> TestResult {
    let fixture = Fixture::new()?;
    let mut host = dirty_workspace(&fixture)?;
    let context = host.functional_context()?;
    let before = active(&host)?;
    let request = request_close(&host)?;
    let (blocked, _) = host.run_captured(&context, find_input(), true, None)?;
    assert!(blocked.dispatch.global_action_events().is_empty());
    assert!(!search_visible(&host)?);
    assert_eq!(active(&host)?, before);
    assert_eq!(pending(&host)?, Some(request));

    let owner = &host.workspace.as_ref().ok_or("workspace")?.owner;
    let cancelled = owner.borrow_mut().cancel_close_request(request)?;
    cancelled.binding_epoch?;
    cancelled.outcome?;
    let (allowed, _) = host.run_captured(&context, find_input(), true, None)?;
    assert_eq!(allowed.dispatch.global_action_events().len(), 1);
    assert!(search_visible(&host)?);
    assert_eq!(active(&host)?, before);
    assert_eq!(pending(&host)?, None);
    Ok(())
}

#[test]
fn dirty_close_shortcut_already_drawn_does_not_apply_when_request_arrives_before_forwarding()
-> TestResult {
    let fixture = Fixture::new()?;
    let mut host = dirty_workspace(&fixture)?;
    let context = host.functional_context()?;
    let before = active(&host)?;
    host.prepare_capture(context.cumulative_frame_nr())?;
    let mut capture = CapturedPasses::default();
    let output = context.run_ui(find_input(), |ui| capture.run(&mut host, ui, true));
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();

    let request = request_close(&host)?;
    let (finished, _) = host.finish_captured(capture, completed, None)?;
    assert_eq!(finished.dispatch.global_action_events().len(), 1);
    assert!(!search_visible(&host)?);
    assert_eq!(active(&host)?, before);
    assert_eq!(pending(&host)?, Some(request));
    Ok(())
}

fn dirty_workspace(fixture: &Fixture) -> TestResult<StorybookHost> {
    let mut host = fixture.start(Vec::new())?;
    let before = active(&host)?;
    host.input_focus_text()?;
    host.input_events(vec![egui::Event::Text("dirty".into())])?;
    assert_ne!(active(&host)?, before);
    assert!(!search_visible(&host)?);
    Ok(host)
}

#[test]
fn dirty_close_shortcut_stays_blocked_when_the_pending_tab_is_removed() -> TestResult {
    let fixture = Fixture::new()?;
    let mut host = dirty_workspace(&fixture)?;
    let request = request_close(&host)?;
    let path = fixture.directory.path().join("remaining.md");
    std::fs::write(&path, "remaining body")?;
    let owner = &host.workspace.as_ref().ok_or("workspace")?.owner;
    {
        let mut owner = owner.borrow_mut();
        owner
            .select_document(&path, SelectionIntent::Foreground)?
            .binding_epoch?;
        owner
            .close_documents_bulk(WorkspaceBulkClose::Others(1))?
            .binding_epoch?;
        assert_eq!(owner.view().pending_close_confirm, None);
        assert_eq!(owner.pending_close_request(), Some(request));
    }
    let before = active(&host)?;
    assert!(matches!(&before, ActiveDocumentView::Text { path: active, .. } if active == &path));
    let context = host.functional_context()?;
    let (blocked, _) = host.run_captured(&context, find_input(), true, None)?;
    assert!(blocked.dispatch.global_action_events().is_empty());
    assert!(!search_visible(&host)?);
    assert_eq!(active(&host)?, before);
    assert_eq!(pending(&host)?, Some(request));
    Ok(())
}

fn request_close(host: &StorybookHost) -> TestResult<WorkspaceCloseRequest> {
    let mut owner = host
        .workspace
        .as_ref()
        .ok_or("workspace")?
        .owner
        .borrow_mut();
    let operation = owner.request_close_document(0)?;
    operation.binding_epoch?;
    assert_eq!(
        operation.outcome.outcome,
        WorkspaceCloseOutcome::PendingConfirmation { index: 0 }
    );
    owner
        .pending_close_request()
        .ok_or_else(|| "pending request".into())
}

fn pending(host: &StorybookHost) -> TestResult<Option<WorkspaceCloseRequest>> {
    let owner = host.workspace.as_ref().ok_or("workspace")?.owner.borrow();
    Ok(owner.pending_close_request())
}

fn search_visible(host: &StorybookHost) -> TestResult<bool> {
    let owner = host.workspace.as_ref().ok_or("workspace")?.owner.borrow();
    Ok(owner.view().search?.is_some_and(|search| search.visible))
}

fn active(host: &StorybookHost) -> TestResult<ActiveDocumentView> {
    let owner = host.workspace.as_ref().ok_or("workspace")?.owner.borrow();
    Ok(owner.view().active)
}

fn find_input() -> egui::RawInput {
    let mut input = FunctionalRunState::input();
    let modifiers = egui::Modifiers {
        command: true,
        mac_cmd: cfg!(target_os = "macos"),
        ctrl: !cfg!(target_os = "macos"),
        ..egui::Modifiers::default()
    };
    input.events = FunctionalRunState::key(egui::Key::F, modifiers);
    input
}
