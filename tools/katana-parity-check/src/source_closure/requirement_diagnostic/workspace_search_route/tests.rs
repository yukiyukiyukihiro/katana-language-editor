use super::{UI, WORKSPACE, verify};
use crate::source_closure::fixed_reference::SdkSourceRoot;

fn fixed() -> Result<(String, String), String> {
    let sdk = SdkSourceRoot::open_default()?;
    let read = |path| String::from_utf8(sdk.read(path)?).map_err(|e| e.to_string());
    Ok((read(UI)?, read(WORKSPACE)?))
}

#[test]
fn fixed_source_proves_runtime_search_and_independent_history_routes() -> Result<(), String> {
    let (ui, workspace) = fixed()?;
    let anchors = verify(&ui, &workspace)?;
    assert!(
        anchors
            .iter()
            .any(|a| a.distinction == "typed_workspace_search_call")
    );
    assert!(
        anchors
            .iter()
            .any(|a| a.distinction == "independent_history_remove")
    );
    assert!(
        anchors
            .iter()
            .any(|a| a.distinction == "auxiliary_workspace_type_declaration")
    );
    Ok(())
}

#[test]
fn fixed_source_mutations_that_break_the_link_are_rejected() -> Result<(), String> {
    let (ui, workspace) = fixed()?;
    let no_search = ui.replace(
        "search_workspace(\n            workspace,",
        "other_search(\n            workspace,",
    );
    assert_ne!(ui, no_search);
    assert!(verify(&no_search, &workspace).is_err());
    let no_history_change = ui.replace(
        "search.md_history.remove_term(&term)",
        "search.md_search.query.clear()",
    );
    assert_ne!(ui, no_history_change);
    assert!(verify(&no_history_change, &workspace).is_err());
    Ok(())
}
