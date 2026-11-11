use super::{CALLER, ROUTE, WRAPPER, find_if, find_statement, method, verify};
use crate::source_closure::fixed_reference::SdkSourceRoot;

#[test]
fn fixed_document_tab_drag_connects_callers_to_both_guards() -> Result<(), String> {
    let sdk = SdkSourceRoot::open_default()?;
    let read = |path| String::from_utf8(sdk.read(path)?).map_err(|error| error.to_string());
    let caller = read(CALLER)?;
    let wrapper = read(WRAPPER)?;
    let route = read(ROUTE)?;
    assert_eq!(verify(&caller, &wrapper, &route)?.len(), 9);
    let unrelated = wrapper.replace("DOCUMENT_TAB_DRAG_ID, self.idx", "OTHER_ID, self.idx");
    assert!(verify(&caller, &unrelated, &route).is_err());
    Ok(())
}

#[test]
fn required_guards_are_not_accepted_when_changed() -> Result<(), String> {
    let source = "impl Ops { fn route(&self) { if !response.drag_stopped() { return None; } } }";
    let file = syn::parse_file(source).map_err(|error| error.to_string())?;
    let method = method(&file, "route")?;
    assert!(find_if(method, "!response.drag_stopped()", "return None;").is_ok());
    assert!(find_if(method, "response.drag_stopped()", "return None;").is_err());
    assert!(find_if(method, "!response.drag_stopped()", "return;").is_err());
    Ok(())
}

#[test]
fn required_statement_is_not_accepted_when_replaced() -> Result<(), String> {
    let file = syn::parse_file("impl Ops { fn route(&self) { render_ghost(ui, ghost_rect); } }")
        .map_err(|error| error.to_string())?;
    let method = method(&file, "route")?;
    assert!(find_statement(method, "render_ghost(ui, ghost_rect);").is_ok());
    assert!(find_statement(method, "render_ghost(ui, tab_rect);").is_err());
    Ok(())
}
