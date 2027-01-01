#[path = "text_edit_history/support.rs"]
mod support;

#[path = "text_edit_history/same_frame.rs"]
mod same_frame;

use egui::{Context, Id, text_selection::CCursorRange};
use support::{Snapshot, add_checkpoint, external_body_change, frame, setup_typed, undo};

fn run_external(checkpoint: bool, stable_idle: bool) -> Result<Snapshot, String> {
    let ctx = Context::default();
    let id = Id::new("external-body-history");
    let mut text = String::new();
    setup_typed(&ctx, id, &mut text)?;
    if stable_idle {
        frame(&ctx, id, &mut text, 3.0, Vec::new())?;
    }
    if checkpoint {
        add_checkpoint(&ctx, id, &text)?;
    }
    let change_time = if stable_idle { 3.1 } else { 2.1 };
    external_body_change(&ctx, id, &mut text, change_time)?;
    undo(&ctx, id, &mut text, change_time + 0.1)
}

fn cursor_at(index: usize) -> CCursorRange {
    CCursorRange::one(egui::text::CCursor::new(index))
}

#[test]
fn actual_text_edit_typing_and_initial_history_are_observed() -> Result<(), String> {
    let ctx = Context::default();
    let id = Id::new("actual-text-edit-typing");
    let mut text = String::new();
    setup_typed(&ctx, id, &mut text)?;
    let initial_point = frame(&ctx, id, &mut text, 3.0, Vec::new())?;
    assert_eq!(initial_point.text, "a");
    assert_eq!(initial_point.cursor, cursor_at(1));
    assert!(initial_point.has_focus);
    assert!(initial_point.can_undo);
    Ok(())
}

#[test]
fn early_external_change_without_checkpoint_undoes_to_empty() -> Result<(), String> {
    let undone = run_external(false, false)?;
    assert_eq!(undone.text, "");
    assert_eq!(undone.cursor, cursor_at(0));
    assert!(!undone.can_undo);
    assert!(undone.can_redo);
    Ok(())
}

#[test]
fn stable_focused_idle_without_checkpoint_restores_typed_text() -> Result<(), String> {
    let undone = run_external(false, true)?;
    assert_eq!(undone.text, "a");
    assert_eq!(undone.cursor, cursor_at(1));
    assert!(undone.can_undo);
    assert!(undone.can_redo);
    Ok(())
}

#[test]
fn early_external_change_with_text_edit_checkpoint_restores_typed_text() -> Result<(), String> {
    let undone = run_external(true, false)?;
    assert_eq!(undone.text, "a");
    assert_eq!(undone.cursor, cursor_at(1));
    assert!(undone.can_undo);
    assert!(undone.can_redo);
    Ok(())
}

#[test]
fn focused_and_surrendered_idle_have_distinct_flux_behavior() -> Result<(), String> {
    let focused_ctx = Context::default();
    let focused_id = Id::new("focused-idle-flux");
    let mut focused_text = String::new();
    setup_typed(&focused_ctx, focused_id, &mut focused_text)?;
    let focused = frame(&focused_ctx, focused_id, &mut focused_text, 3.0, Vec::new())?;
    assert!(focused.has_focus);
    assert!(focused.can_undo);
    assert!(!focused.in_flux);

    let surrendered_ctx = Context::default();
    let surrendered_id = Id::new("surrendered-idle-flux");
    let mut surrendered_text = String::new();
    setup_typed(&surrendered_ctx, surrendered_id, &mut surrendered_text)?;
    surrendered_ctx.memory_mut(|memory| memory.surrender_focus(surrendered_id));
    let surrendered = frame(
        &surrendered_ctx,
        surrendered_id,
        &mut surrendered_text,
        3.0,
        Vec::new(),
    )?;
    assert!(!surrendered.has_focus);
    assert!(surrendered.can_undo);
    assert!(surrendered.in_flux);
    Ok(())
}
