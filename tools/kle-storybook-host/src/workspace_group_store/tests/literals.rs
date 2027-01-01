pub(super) const SETTINGS_BEFORE: &str = r#"{
  "version":"fixture-owned",
  "workspace":{
    "last_workspace":"/keep","open_tabs":["old"],"active_tab_idx":0,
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

pub(super) const SETTINGS_AFTER: &str = r#"{
  "version":"fixture-owned",
  "workspace":{
    "last_workspace":"/keep","open_tabs":["A","B"],"active_tab_idx":1,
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

pub(super) const GLOBAL_BEFORE: &str = r#"{
  "persisted":["/keep","a","a"],"histories":["/old","/keep"],
  "open_workspace_tabs":["a","/keep"],"active_workspace":"/keep",
  "future_global":{"nested":[null,{"history":[false,"keep"]}],"empty":[]}
}"#;

pub(super) const GLOBAL_AFTER: &str = r#"{
  "persisted":["/keep","a","a"],"histories":["/old","/keep"],
  "open_workspace_tabs":["a","/keep"],"active_workspace":"a",
  "future_global":{"nested":[null,{"history":[false,"keep"]}],"empty":[]}
}"#;

pub(super) const SESSION_AFTER: &str = r##"{
  "version":2,"tabs":[{"path":"A","pinned":false},{"path":"B","pinned":true}],
  "active_path":"Katana://Guide","expanded_directories":["x"],"groups":[
    {"id":"empty","name":"empty","color_hex":"#112233","collapsed":false,"members":[]},
    {"id":"demo","name":"demo","color_hex":"#112233","collapsed":true,"members":["Katana://Guide"]},
    {"id":"g","name":"g","color_hex":"#112233","collapsed":false,"members":["missing","A","A"]},
    {"id":"g","name":"g","color_hex":"#112233","collapsed":false,"members":["B"]}
  ]
}"##;
