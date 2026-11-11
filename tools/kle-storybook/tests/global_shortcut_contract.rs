#[path = "global_shortcut_contract/support.rs"]
mod support;

use katana_language_editor::HostProjectionProvider;
use support::{
    TestResult,
    fixture::Case,
    root_navigation::{Dispatch, RootCase},
};

#[test]
fn actual_shortcut_saves_before_same_frame_text() -> TestResult {
    let mut case = Case::new()?;
    let before = case.host.state();
    let original = case.read()?;
    let save = case.capture()?;
    assert_eq!(case.host.state(), before);
    assert_eq!(case.read()?, original);
    assert!(case.log.take().is_none());
    case.input(save, &original)?;
    assert!(matches!(
        case.log.take(),
        Some(kle_storybook_host::WorkspaceEffectOutcome::Applied)
    ));
    assert!(matches!(
        case.log.take(),
        Some(kle_storybook_host::WorkspaceEffectOutcome::Applied)
    ));
    assert!(case.log.take().is_none());
    assert_eq!(case.read()?, before.text);
    let after = case.host.state();
    assert_ne!(after.text, before.text);
    assert!(after.dirty);
    assert_eq!(after.undo_len, before.undo_len + 1);
    Ok(())
}

#[test]
fn actual_shortcut_failed_save_preserves_notice_after_same_frame_text() -> TestResult {
    let mut case = Case::new()?;
    std::fs::write(&case.path, "external writer")?;
    let before = case.host.state();
    let save = case.capture()?;
    assert_eq!(case.host.state(), before);
    assert_eq!(case.read()?, "external writer");
    assert!(case.log.take().is_none());
    case.input(save, "external writer")?;
    let Some(kle_storybook_host::WorkspaceEffectOutcome::OperationRejected(error)) =
        case.log.take()
    else {
        return Err("expected typed save rejection".into());
    };
    assert!(matches!(
        case.log.take(),
        Some(kle_storybook_host::WorkspaceEffectOutcome::Applied)
    ));
    assert!(case.log.take().is_none());
    assert_eq!(
        case.host.last_effect_error().as_deref(),
        Some(error.to_string().as_str())
    );
    assert_eq!(case.read()?, "external writer");
    let after = case.host.state();
    assert_ne!(after.text, before.text);
    assert!(after.dirty);
    assert_eq!(after.undo_len, before.undo_len + 1);
    Ok(())
}

#[test]
fn actual_global_action_requests_wakeup_without_document_effect() -> TestResult {
    let mut case = RootCase::new(Some(0))?;
    install_action(&mut case)?;
    render_idle(&mut case)?;
    case.provider.reset_prepared_activity();
    let before = case.owner.borrow().view().active;
    let (frame, output) =
        support::render::RenderDriver::render(&case.context, &mut case.root, vec![key()])?;
    output.drop_without_applying_deltas();
    assert!(case.provider.prepared_activity());
    assert_eq!(case.owner.borrow().view().active, before);
    forward_once(&mut case, &frame)?;
    assert_eq!(case.owner.borrow().view().active, before);
    case.provider.reset_prepared_activity();
    render_idle(&mut case)?;
    assert!(!case.provider.prepared_activity());
    Ok(())
}

fn install_action(case: &mut RootCase) -> TestResult {
    let lease = case
        .provider
        .synchronize_lease()
        .map_err(|error| format!("{error:?}"))?;
    let action = katana_ui_core::egui::text_command_surface::KucGlobalAction::new(
        katana_ui_core::egui::text_command_surface::KucGlobalActionTarget::from_opaque_bytes(
            b"global-activity",
        ),
        "Activity",
        katana_ui_core::egui::text_command_surface::KucGlobalShortcut::new(
            egui::Key::F,
            egui::Modifiers::ALT,
        ),
    );
    case.root
        .synchronize_with_lease(
            lease.with_global_actions(
                katana_ui_core::egui::text_command_surface::KucGlobalActionsProjection::new(
                    "Actions",
                )
                .action(action),
            ),
        )
        .map_err(|error| format!("{error:?}"))?;
    Ok(())
}

fn render_idle(case: &mut RootCase) -> TestResult {
    let (idle, output) =
        support::render::RenderDriver::render(&case.context, &mut case.root, Vec::new())?;
    output.drop_without_applying_deltas();
    drop(idle);
    Ok(())
}

fn forward_once(
    case: &mut RootCase,
    frame: &katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
) -> TestResult {
    let receipt = case
        .root
        .forward_global_events_once(frame, &mut Dispatch)
        .map_err(|error| format!("{error:?}"))?;
    assert_eq!(receipt.event_cardinality(), 1);
    assert!(receipt.consumed_once());
    Ok(())
}

fn key() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::F,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::ALT,
    }
}
