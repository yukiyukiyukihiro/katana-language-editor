use super::{CONTEXT, KEYS, capture, capture_text, fixed_text};
use crate::source_closure::fixed_reference::fixed_reference_root;
use crate::source_closure::requirement_diagnostic::file_command_route::SHORTCUTS;

#[test]
fn anchors_fixed_context_priority_and_editor_reservation() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let result = capture(root, &fixed_text(root, SHORTCUTS)?)?;
    let guards = &result.context_priority.ordered_statements;
    assert!(
        guards
            .first()
            .ok_or("missing priority")?
            .raw
            .contains("is_recording")
    );
    let editor = &result.editor_reservation.ordered_statements;
    assert!(
        editor
            .iter()
            .any(|guard| guard.raw.contains("modifiers.shift && !modifiers.alt"))
    );
    Ok(())
}

#[test]
fn rejects_changed_priority_and_paste_exception() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let context = fixed_text(root, CONTEXT)?;
    let keys = fixed_text(root, KEYS)?;
    let shortcuts = fixed_text(root, SHORTCUTS)?;
    let reordered = context.replacen("Self::is_recording(ctx)", "Self::is_modal_active(state)", 1);
    let broadened = keys.replace("modifiers.shift && !modifiers.alt", "modifiers.shift");
    assert_ne!(reordered, context);
    assert_ne!(broadened, keys);
    assert!(capture_text(&reordered, &keys, &shortcuts).is_err());
    assert!(capture_text(&context, &broadened, &shortcuts).is_err());
    Ok(())
}
