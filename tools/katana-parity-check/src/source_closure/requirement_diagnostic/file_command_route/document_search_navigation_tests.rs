use super::{
    MATCHES, capture_movement, fixed_text,
    preview::{PREVIEW_METHODS, capture_preview},
};
use crate::source_closure::fixed_reference::fixed_reference_root;

#[test]
fn rejects_wrong_previous_wrap_and_missing_empty_match_guard() -> Result<(), String> {
    let source = fixed_text(fixed_reference_root()?, MATCHES)?;
    for (old, new) in [
        ("current_index + len - 1", "current_index + 1"),
        ("if matches.is_empty()", "if !matches.is_empty()"),
    ] {
        assert!(source.contains(old));
        let changed = if old.contains("current_index") {
            source.replacen(old, new, 1)
        } else {
            source.replace(old, new)
        };
        assert!(capture_movement(&changed, "navigate_prev", "len - 1", &[]).is_err());
    }
    Ok(())
}

#[test]
fn rejects_detached_preview_scroll_and_missing_local_consumption() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let [viewer, inline, code] = PREVIEW_METHODS else {
        return Err("unexpected preview witness inventory".into());
    };
    for (spec, old, new) in [
        (
            viewer,
            "search_scroll_pending(search_scroll_pending)",
            "search_scroll_pending(false)",
        ),
        (
            inline,
            "self.search_scroll_pending = false;",
            "self.search_scroll_pending = true;",
        ),
        (
            code,
            "*search_scroll_pending = false;",
            "*search_scroll_pending = true;",
        ),
    ] {
        let source = fixed_text(root, spec.path)?;
        assert!(source.contains(old));
        assert!(capture_preview(spec, &source.replace(old, new)).is_err());
    }
    Ok(())
}
