use super::super::super::fixed_reference::SdkSourceRoot;
use super::super::super::requirement_diagnostic::toggle_collapse::verify;

const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_tertiary.rs";
const HANDLER: &str = "crates/katana-ui/src/app/action/process_group_lifecycle.rs";

#[test]
fn fixed_toggle_dispatch_and_guarded_continuation_are_diagnostic_only() -> Result<(), String> {
    let sdk = SdkSourceRoot::open_default()?;
    let dispatch = String::from_utf8(sdk.read(DISPATCH)?).map_err(|e| e.to_string())?;
    let handler = String::from_utf8(sdk.read(HANDLER)?).map_err(|e| e.to_string())?;
    verify(&dispatch, &handler)?;
    assert_handler_mutations_rejected(&dispatch, &handler);
    assert_other_dispatch_rejected(&dispatch, &handler);
    Ok(())
}

fn assert_handler_mutations_rejected(dispatch: &str, handler: &str) {
    for changed in [
        handler.replace("unwrap_or(0)", "unwrap_or(1)"),
        handler.replace("self.save_workspace_state();", ""),
        handler.replace(
            "if !group_members.contains(&path_str)",
            "if group_members.contains(&path_str)",
        ),
        handler.replace(
            ".position(|d| !group_members.contains",
            ".position(|d| group_members.contains",
        ),
        handler.replace(
            "self.state.document.active_doc_idx = new_idx;",
            "self.state.document.active_doc_idx = None;",
        ),
    ] {
        assert!(verify(dispatch, &changed).is_err());
    }
}

fn assert_other_dispatch_rejected(dispatch: &str, handler: &str) {
    assert!(
        verify(
            &dispatch.replace(
                "handle_action_toggle_collapse_tab_group(group_id)",
                "handle_action_close_tab_group(group_id)"
            ),
            handler,
        )
        .is_err()
    );
}
