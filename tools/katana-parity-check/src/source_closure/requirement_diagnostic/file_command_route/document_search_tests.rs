use super::{DISPATCH, METHODS, capture, capture_method, dispatch, fixed_text};
use crate::source_closure::fixed_reference::fixed_reference_root;

#[test]
fn captures_document_search_input_and_query_routes() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let routes = capture(root)?;
    assert_eq!(routes.len(), METHODS.len() + 1);
    Ok(())
}

#[test]
fn rejects_changed_focus_close_and_query_matching() -> Result<(), String> {
    let root = fixed_reference_root()?;
    for (name, from, to) in [
        (
            "handle_input_events",
            "response.request_focus()",
            "response.surrender_focus()",
        ),
        (
            "handle_input_events",
            "response.lost_focus()",
            "response.has_focus()",
        ),
        ("compute_matches", "Event::Code(_)", "Event::Html(_)"),
        (
            "refresh_doc_search_matches",
            "doc_search_active_index = 0",
            "doc_search_active_index = 1",
        ),
    ] {
        let spec = METHODS
            .iter()
            .find(|spec| spec.method == name)
            .ok_or(name)?;
        let source = fixed_text(root, spec.path)?;
        assert!(source.contains(from));
        assert!(capture_method(spec, &source.replacen(from, to, 1)).is_err());
    }
    Ok(())
}

#[test]
fn rejects_toggle_close_without_clearing_matches() -> Result<(), String> {
    let source = fixed_text(fixed_reference_root()?, DISPATCH)?;
    let needle = "self.state.search.doc_search_matches.clear();";
    assert!(source.contains(needle));
    assert!(dispatch(&source.replacen(needle, "", 1)).is_err());
    Ok(())
}
