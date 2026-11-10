use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub(super) fn single(timestamp: i64, member: &Path, expanded: &[PathBuf]) -> Value {
    session(
        json!([group(timestamp, member)]),
        json!([]),
        Value::Null,
        expanded,
    )
}

pub(super) fn duplicate(member: &Path, other: &Path, expanded: &[PathBuf]) -> Value {
    session(
        json!([group(0, member), group(0, other)]),
        json!([]),
        Value::Null,
        expanded,
    )
}

pub(super) fn rich(
    pinned: &Path,
    selected: &Path,
    members: &[PathBuf],
    expanded: &[PathBuf],
) -> Value {
    let mut groups = vec![
        json!({"id":"keep","name":" retained raw ","color_hex":"#unparsed",
            "collapsed":true,"members":[pinned.to_string_lossy(), "unchanged"]}),
        json!({"id":"demo","name":"demo raw","color_hex":"",
            "collapsed":false,"members":["Katana://keep"]}),
    ];
    groups.extend(members.iter().map(|member| group(0, member)));
    let tabs = json!([
        {"path":pinned.to_string_lossy(),"pinned":true},
        {"path":selected.to_string_lossy(),"pinned":false}
    ]);
    session(
        Value::Array(groups),
        tabs,
        json!(selected.to_string_lossy()),
        expanded,
    )
}

fn group(timestamp: i64, member: &Path) -> Value {
    json!({"id":format!("group_{timestamp}"),"name":"","color_hex":"",
        "collapsed":false,"members":[member.to_string_lossy()]})
}

fn session(groups: Value, tabs: Value, active: Value, expanded: &[PathBuf]) -> Value {
    let mut expanded = expanded
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    expanded.sort();
    json!({"version":2,"tabs":tabs,"active_path":active,
        "expanded_directories":expanded,"groups":groups})
}

pub(super) fn ancestors(member: &Path) -> Vec<PathBuf> {
    member
        .parent()
        .into_iter()
        .flat_map(Path::ancestors)
        .filter(|path| !path.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .collect()
}
