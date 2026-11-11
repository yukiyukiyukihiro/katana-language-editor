use super::{DISPATCH, HANDLER, verify};
use crate::source_closure::fixed_reference::SdkSourceRoot;

fn fixed_sources() -> Result<(String, String), String> {
    let root = SdkSourceRoot::open_default()?;
    let read = |path| String::from_utf8(root.read(path)?).map_err(|error| error.to_string());
    Ok((read(DISPATCH)?, read(HANDLER)?))
}

#[test]
fn fixed_toggle_task_list_source_has_all_runtime_routes() -> Result<(), String> {
    let (dispatch, handler) = fixed_sources()?;
    let routes = verify(&dispatch, &handler)?;
    assert_eq!(routes.len(), 5);
    assert_eq!(routes[0].path, DISPATCH);
    for expected in [
        "active_document_missing_return",
        "task_span_missing_branch",
        "invalid_range_guard",
        "replace_range_effect",
    ] {
        assert!(routes.iter().any(|route| route.distinction == expected));
    }
    Ok(())
}

#[test]
fn dispatch_must_reach_the_toggle_handler() -> Result<(), String> {
    let (dispatch, handler) = fixed_sources()?;
    let changed = dispatch.replace(
        "} => self.handle_toggle_task_list(global_index, new_state),",
        "} => self.handle_other_action(global_index, new_state),",
    );
    assert_ne!(changed, dispatch);
    assert!(verify(&changed, &handler).is_err());
    Ok(())
}

#[test]
fn missing_active_document_route_is_rejected() -> Result<(), String> {
    let (dispatch, handler) = fixed_sources()?;
    let changed = handler.replace(
        "let (path, content) = if let Some(doc) = self.state.active_document_mut() {",
        "let (path, content) = if let Some(document) = self.state.active_document_mut() {",
    );
    assert_ne!(changed, handler);
    assert!(verify(&dispatch, &changed).is_err());
    Ok(())
}

#[test]
fn missing_span_route_is_rejected() -> Result<(), String> {
    let (dispatch, handler) = fixed_sources()?;
    let changed = handler.replace(
        "if let Some(span) = spans.get(global_index) {",
        "if let Some(task_span) = spans.get(global_index) {",
    );
    assert_ne!(changed, handler);
    assert!(verify(&dispatch, &changed).is_err());
    Ok(())
}

#[test]
fn invalid_range_and_replace_effect_are_required() -> Result<(), String> {
    let (dispatch, handler) = fixed_sources()?;
    let invalid_range = handler.replace(
        "span.start <= span.end && span.end <= doc.buffer.len()",
        "span.start <= span.end",
    );
    assert_ne!(invalid_range, handler);
    assert!(verify(&dispatch, &invalid_range).is_err());
    let replacement = handler.replace(
        "doc.buffer.replace_range(span.clone(), &replacement);",
        "doc.buffer.insert_str(span.start, &replacement);",
    );
    assert_ne!(replacement, handler);
    assert!(verify(&dispatch, &replacement).is_err());
    Ok(())
}
