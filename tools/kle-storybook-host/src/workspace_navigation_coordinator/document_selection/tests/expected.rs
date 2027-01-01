use super::{
    literals,
    support::{Fixture, TestResult, read},
};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub(super) fn settings(tabs: &[PathBuf], active: Option<usize>) -> Value {
    let tabs = tabs
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    json!({"version":"complete-caller", "workspace": {
        "last_workspace":"/keep", "open_tabs":tabs,"active_tab_idx":active,
        "ignored_directories":["keep"],"max_depth":7,"visible_extensions":["md"],
        "extensionless_excludes":["keep"],"restore_session":true,
        "open_workspace_in_tabs":false,"enable_drawio_mount":false,
        "future_workspace":{"nested":[null,{"s":"keep","n":17}],"empty":{}}
    },"theme":{"future_theme":{"palette":["keep",null]}},
    "editor":{"future_editor":[false,[],{"keep":null}]},
    "extra":[{"key":"keep","value":"unchanged"}],
    "future_root":{"arr":[1,null,{"deep":[true,"keep"]}]}})
}

pub(super) fn session(
    tabs: &[(PathBuf, bool)],
    active: Option<&Path>,
    expanded: &[PathBuf],
) -> Value {
    let tabs = tabs
        .iter()
        .map(|(path, pinned)| json!({"path":path.display().to_string(),"pinned":pinned}))
        .collect::<Vec<_>>();
    let mut expanded = expanded
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    expanded.sort();
    json!({"version":2,"tabs":tabs,"active_path":active.map(|path|path.display().to_string()),
    "expanded_directories":expanded,"groups":[
        {"id":"g","name":"first","color_hex":"#123456","collapsed":true,"members":["A","A","./A"]},
        {"id":"g","name":"second","color_hex":"#123456","collapsed":false,"members":[]},
        {"id":"demo","name":"demo","color_hex":"#123456","collapsed":true,"members":["Katana://keep"]}
    ]})
}

pub(super) fn assert_session(f: &Fixture, expected: Value) -> TestResult {
    let mut actual = read(&f.session_path()?)?;
    let array = actual
        .get_mut("expanded_directories")
        .and_then(Value::as_array_mut)
        .ok_or("expanded array")?;
    array.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
    assert_eq!(actual, expected);
    Ok(())
}

pub(super) fn all(
    f: &Fixture,
    tabs: &[(PathBuf, bool)],
    active: Option<usize>,
    expanded: &[PathBuf],
) -> TestResult {
    let paths = tabs
        .iter()
        .map(|(path, _pin)| path.clone())
        .collect::<Vec<_>>();
    assert_eq!(f.documents.settings(), settings(&paths, active));
    assert_eq!(
        read(&f.path("settings/settings.json"))?,
        settings(&paths, active)
    );
    let global: Value = serde_json::from_str(literals::GLOBAL_AFTER)?;
    assert_eq!(f.documents.global(), global);
    assert_eq!(read(&f.path("global/workspace.json"))?, global);
    let active_path = match active {
        Some(index) => Some(tabs.get(index).ok_or("active slot")?.0.as_path()),
        None => None,
    };
    assert_session(f, session(tabs, active_path, expanded))?;
    assert_eq!(f.error, None);
    Ok(())
}

pub(super) fn ancestors(path: &Path) -> Vec<PathBuf> {
    let mut paths = vec![PathBuf::from("x")];
    let mut parent = path.parent();
    while let Some(directory) = parent {
        if !directory.as_os_str().is_empty() {
            paths.push(directory.to_owned());
        }
        parent = directory.parent();
    }
    paths
}
