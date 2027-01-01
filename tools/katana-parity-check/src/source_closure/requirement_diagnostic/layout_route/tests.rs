use super::{MUTATION, REOPEN, RESET, STATE, verify};
use crate::source_closure::fixed_reference::SdkSourceRoot;

fn sources() -> Result<(String, String, String, String), String> {
    let root = SdkSourceRoot::open_default()?;
    let read = |path| String::from_utf8(root.read(path)?).map_err(|e| e.to_string());
    Ok((read(STATE)?, read(MUTATION)?, read(REOPEN)?, read(RESET)?))
}

#[test]
fn fixed_checkout_has_distinct_ast_anchors() -> Result<(), String> {
    let (state, mutation, reopen, reset) = sources()?;
    let anchors = verify(&state, &mutation, &reopen, &reset)?;
    assert_eq!(anchors.len(), 3);
    assert_eq!(anchors[0].distinction, "concrete_layout_state_mutation");
    assert_eq!(
        anchors[1].distinction,
        "same_session_tab_reopen_not_layout_restore"
    );
    assert_eq!(anchors[2].distinction, "workspace_change_layout_reset");
    assert!(
        anchors
            .iter()
            .all(|a| a.start_line > 0 && a.end_line >= a.start_line)
    );
    Ok(())
}

#[test]
fn rejects_missing_mutation_reopen_or_reset() -> Result<(), String> {
    let (state, mutation, reopen, reset) = sources()?;
    assert!(
        verify(
            &state,
            &mutation.replace("t.state.direction = dir", "t.state.direction = order"),
            &reopen,
            &reset
        )
        .is_err()
    );
    assert!(
        verify(
            &state,
            &mutation,
            &reopen.replace("parse_session_json", "ignored_session_json"),
            &reset
        )
        .is_err()
    );
    assert!(
        verify(
            &state,
            &mutation,
            &reopen,
            &reset.replace("tab_split_states.clear()", "tab_split_states.truncate(0)")
        )
        .is_err()
    );
    Ok(())
}
