use super::{METHODS, capture, fixed_text, method};
use crate::source_closure::fixed_reference::fixed_reference_root;

#[test]
fn connects_cursor_delivery_and_normal_buffer_mutation() -> Result<(), String> {
    let root = fixed_reference_root()?;
    assert_eq!(capture(root)?.len(), 11);
    Ok(())
}

#[test]
fn rejects_dirty_update_and_selection_regressions() -> Result<(), String> {
    let root = fixed_reference_root()?;
    for (name, old, new) in [
        (
            "update_buffer",
            "self.is_dirty = true",
            "self.is_dirty = false",
        ),
        (
            "apply_pending_cursor",
            "CharIndex(char_end)",
            "CharIndex(char_start)",
        ),
        ("wrap_inline", "selected.is_empty()", "!selected.is_empty()"),
    ] {
        let spec = METHODS.iter().find(|spec| spec.name == name).ok_or(name)?;
        let text = fixed_text(root, spec.path)?;
        assert!(text.contains(old));
        assert!(method(spec, &text.replacen(old, new, 1)).is_err());
    }
    Ok(())
}
