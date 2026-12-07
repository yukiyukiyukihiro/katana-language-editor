use super::{CALLER, DRAG, ROUTE, WRAPPER, find_if, find_statement, method, no_action, verify};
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
fn fixed_drag_has_distinct_no_action_routes() -> Result<(), String> {
    let sdk = SdkSourceRoot::open_default()?;
    let drag = String::from_utf8(sdk.read(DRAG)?).map_err(|error| error.to_string())?;
    let routes = no_action::verify(&drag)?;
    assert_eq!(routes.len(), 4);
    assert_eq!(
        routes
            .iter()
            .map(|route| (
                route.start_line,
                route.start_column,
                route.end_line,
                route.end_column
            ))
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        4
    );
    Ok(())
}

#[test]
fn no_action_routes_reject_altered_movement_condition() -> Result<(), String> {
    let sdk = SdkSourceRoot::open_default()?;
    let drag = String::from_utf8(sdk.read(DRAG)?).map_err(|error| error.to_string())?;
    let altered = drag.replacen(
        "src != to_physical && src + 1 != to_physical",
        "src == to_physical && src + 1 != to_physical",
        1,
    );
    assert!(no_action::verify(&altered).is_err());
    Ok(())
}

#[test]
fn no_action_routes_reject_altered_conditions_bodies_and_accidental_arm() -> Result<(), String> {
    let sdk = SdkSourceRoot::open_default()?;
    let drag = String::from_utf8(sdk.read(DRAG)?).map_err(|error| error.to_string())?;

    let altered = drag.replacen("!in_group", "in_group", 1);
    assert!(no_action::verify(&altered).is_err());

    let altered = drag.replacen(
        "} else {\n                    None",
        "} else {\n                    Some(AppAction::CloseDocument)",
        1,
    );
    assert!(no_action::verify(&altered).is_err());

    let altered = drag.replacen("None => None", "None => Some(AppAction::CloseDocument)", 1);
    assert!(no_action::verify(&altered).is_err());

    let altered = drag.replacen("is_some_and", "is_none_or", 1);
    assert!(no_action::verify(&altered).is_err());

    let altered = drag.replacen("Some(Some(g_id)) =>", "Some(Some(g_id)) if true =>", 1);
    assert!(no_action::verify(&altered).is_err());

    let altered = drag.replacen(
        "self.maybe_group_change_action(new_group_id)\n",
        "self.maybe_group_change_action(new_group_id);\n        None\n",
        1,
    );
    assert!(no_action::verify(&altered).is_err());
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
