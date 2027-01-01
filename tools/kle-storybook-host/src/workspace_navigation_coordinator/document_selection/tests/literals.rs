pub(super) const SETTINGS: &str = r#"{
  "version":"complete-caller",
  "workspace":{
    "last_workspace":"/keep","open_tabs":["old"],"active_tab_idx":9,
    "ignored_directories":["keep"],"max_depth":7,"visible_extensions":["md"],
    "extensionless_excludes":["keep"],"restore_session":true,
    "open_workspace_in_tabs":false,"enable_drawio_mount":false,
    "future_workspace":{"nested":[null,{"s":"keep","n":17}],"empty":{}}
  },
  "theme":{"future_theme":{"palette":["keep",null]}},
  "editor":{"future_editor":[false,[],{"keep":null}]},
  "extra":[{"key":"keep","value":"unchanged"}],
  "future_root":{"arr":[1,null,{"deep":[true,"keep"]}]}
}"#;

pub(super) const GLOBAL: &str = r#"{
  "persisted":["/keep","a","a"],"histories":["/old","/keep"],
  "open_workspace_tabs":["a","/keep"],"active_workspace":"/keep",
  "future_global":{"nested":[null,{"history":[false,"keep"]}],"empty":[]}
}"#;

pub(super) const GLOBAL_AFTER: &str = r#"{
  "persisted":["/keep","a","a"],"histories":["/old","/keep"],
  "open_workspace_tabs":["a","/keep"],"active_workspace":"a",
  "future_global":{"nested":[null,{"history":[false,"keep"]}],"empty":[]}
}"#;
