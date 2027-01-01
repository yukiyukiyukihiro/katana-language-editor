pub const SETTINGS: &str = r#"{
  "version":"i3-full-caller",
  "workspace":{
    "last_workspace":"/keep","open_tabs":["old"],"active_tab_idx":0,
    "ignored_directories":["keep"],"max_depth":7,"visible_extensions":["md"],
    "extensionless_excludes":["keep"],"restore_session":true,
    "open_workspace_in_tabs":false,"enable_drawio_mount":false,
    "future_workspace":{"nested":[null,{"s":"keep","n":17}],"empty":{}}
  },
  "theme":{"palette":["keep",null]},"editor":{"future":[false,[],{"keep":null}]},
  "extra":[{"key":"keep","value":"unchanged"}],
  "future_root":{"arr":[1,null,{"deep":[true,"keep"]}]}
}"#;

pub const GLOBAL: &str = r#"{
  "persisted":["/keep","a","a"],"histories":["/old","/keep"],
  "open_workspace_tabs":["a","/keep"],"active_workspace":"/keep",
  "future_global":{"nested":[null,{"history":[false,"keep"]}],"empty":[]}
}"#;

pub const SENTINEL: &[u8] = b"{\"old_v2\":[null,17]}\n";
