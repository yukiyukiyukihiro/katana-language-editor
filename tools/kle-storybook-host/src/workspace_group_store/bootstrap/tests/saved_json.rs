use super::{TestResult, fixture::Fixture};
use crate::WorkspaceBootstrap;
use serde_json::{Value, json};
use std::fs;

#[test]
fn d3_full_json_unknowns_retained_and_session_typed_v2() -> TestResult {
    let f = Fixture::new()?;
    let session_bytes = f.v2().to_string();
    f.state(&session_bytes)?;
    let output = WorkspaceBootstrap::restore(f.input()?)?;
    assert_eq!(f.disk("settings.json")?, expected_settings(&f));
    assert_eq!(f.disk("global.json")?, expected_global(&f));
    assert_eq!(
        fs::read(f.store().workspace_state_path(&f.root)?)?,
        session_bytes.as_bytes()
    );
    assert_eq!(
        output.owner.view().settings.settings(),
        expected_settings(&f)
    );
    assert_eq!(output.owner.view().settings.global(), expected_global(&f));
    Ok(())
}

fn expected_settings(f: &Fixture) -> Value {
    json!({"version":"complete-caller",
        "workspace":{"restore_session":true,"open_workspace_in_tabs":false,
            "last_workspace":f.root,"open_tabs":[],"active_tab_idx":null,
            "future_workspace":{"nested":[null,true,17]}},
        "editor":{"future_editor":[false,{"opaque":"kept"}]},
        "future_root":{"empty":{},"list":[1,null,"keep"]}})
}

fn expected_global(f: &Fixture) -> Value {
    json!({"persisted":["/keep","/old","/keep",f.root],
        "histories":["/old","/keep",f.root],"open_workspace_tabs":[f.root,"/keep"],
        "active_workspace":f.root,"future_global":{"nested":[null,{"opaque":[false,"keep"]}]}})
}
