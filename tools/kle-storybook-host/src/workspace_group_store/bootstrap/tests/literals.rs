pub(super) const SETTINGS: &str = r#"{
  "version":"complete-caller",
  "workspace":{"restore_session":true,"open_workspace_in_tabs":false,
    "last_workspace":"/old","open_tabs":[],"active_tab_idx":null,
    "future_workspace":{"nested":[null,true,17]}},
  "editor":{"future_editor":[false,{"opaque":"kept"}]},
  "future_root":{"empty":{},"list":[1,null,"keep"]}
}"#;

pub(super) const GLOBAL: &str = r#"{
  "persisted":["/keep","/old","/keep"],"histories":["/old","/keep"],
  "open_workspace_tabs":["/old","/keep"],"active_workspace":"/old",
  "future_global":{"nested":[null,{"opaque":[false,"keep"]}]}
}"#;

pub(super) const FIRST_SLOT: usize = 0;
pub(super) const SECOND_SLOT: usize = 1;
pub(super) const RAW_INDEX: usize = 91;
pub(super) const NONSTANDARD_VERSION: u32 = 7;
