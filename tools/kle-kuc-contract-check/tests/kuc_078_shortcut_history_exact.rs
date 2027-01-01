use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceRootFactory, KucUiSelectionPhase,
};

const ORIGINAL: &str = "日本語 ⭐️ alpha";
const FORMATTED: &str = "# 日本語 ⭐️ alpha";
const DOCUMENT: &str = "KUC 0.7.8 shortcut history exact";
const HEADING: &str = "Heading 1";
const UNDO: &str = "Undo";

#[path = "kuc_078_shortcut_history_exact/contract.rs"]
mod contract;
#[path = "kuc_078_shortcut_history_exact/support.rs"]
mod support;
use contract::{HistoryCommands, lease};
use support::{activate_pointer, frame, report_observation, show_context_menu};

#[test]
fn restored_selection_survives_the_next_idle_frame_without_resynchronization() -> Result<(), String>
{
    let context = egui::Context::default();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, ORIGINAL, true)?)
        .map_err(|error| format!("initial root: {error:?}"))?;
    acquire_pointer_selection(&context, &mut root)?;
    let snapshot = root
        .ui_selection_before_input()
        .snapshot()
        .cloned()
        .ok_or("focused selection missing")?;
    root.restore_ui_selection_once(&snapshot.restore_request())
        .map_err(|error| format!("selection restore: {error:?}"))?;
    assert_eq!(root.ui_selection_before_input().snapshot(), Some(&snapshot));
    let (settled, _) = frame(&context, &mut root, Vec::new())?;
    assert_eq!(
        settled.ui_selection_after_input().snapshot(),
        Some(&snapshot)
    );
    Ok(())
}
fn acquire_pointer_selection(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
) -> Result<(), String> {
    let (initial, _) = frame(context, root, Vec::new())?;
    let mut next = Some(
        initial
            .interaction_locator()
            .begin_text_focus()
            .map_err(|error| format!("pointer selection: {error:?}"))?,
    );
    while let Some(mut step) = next {
        let mut input = egui::RawInput::default();
        step.apply_to_raw_input_once(&mut input)
            .map_err(|error| format!("pointer input: {error:?}"))?;
        let (closed, _) = frame(context, root, input.events)?;
        next = step
            .advance(closed.interaction_locator())
            .map_err(|error| format!("pointer continuation: {error:?}"))?;
    }
    Ok(())
}
#[test]
fn kuc_078_pointer_toolbar_undo_reports_genuine_snapshot_contract() -> Result<(), String> {
    assert!(ORIGINAL.contains('\u{fe0f}'), "fixture must contain VS16");

    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, ORIGINAL, true)?)
        .map_err(|error| format!("initial root: {error:?}"))?;
    let _ = frame(&context, &mut root, Vec::new())?;
    let (_, initial_full) = frame(&context, &mut root, Vec::new())?;

    assert!(
        root.ui_selection_before_input().snapshot().is_some(),
        "positive control: focused original snapshot missing"
    );
    report_observation(
        "positive-control BeforeInput",
        &root.ui_selection_before_input(),
    );

    let mut commands = HistoryCommands::default();
    let (_, menu_full) = show_context_menu(&context, &mut root, &initial_full)?;
    let (_, formatted_frame, _) = activate_pointer(&context, &mut root, &menu_full, HEADING)?;
    formatted_frame
        .forward_events_once(&mut commands)
        .map_err(|error| format!("heading delivery: {error:?}"))?;
    root.synchronize_with_lease(lease(2, FORMATTED, false)?)
        .map_err(|error| format!("formatted projection: {error:?}"))?;
    let (_, formatted_full) = frame(&context, &mut root, Vec::new())?;

    let (before_undo, undo_frame, _) =
        activate_pointer(&context, &mut root, &formatted_full, UNDO)?;
    undo_frame
        .forward_events_once(&mut commands)
        .map_err(|error| format!("undo delivery: {error:?}"))?;
    assert_eq!(commands.0, ["heading-1", "undo"]);

    let after_input = undo_frame.ui_selection_after_input();
    report_observation("toolbar Undo BeforeInput", &before_undo);
    report_observation("toolbar Undo AfterInput", after_input);

    assert_eq!(before_undo.phase(), KucUiSelectionPhase::BeforeInput);
    assert_eq!(after_input.phase(), KucUiSelectionPhase::AfterInput);
    assert_eq!(before_undo.frame_number(), after_input.frame_number());
    Ok(())
}
