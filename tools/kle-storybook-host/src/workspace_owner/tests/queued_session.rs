use super::{TestResult, fixture::Fixture, save_expectations};
use serde_json::{Value, json};
use std::path::Path;

pub(super) fn expected_expanded(root: &Path) -> Vec<String> {
    let expected: Vec<_> = root
        .ancestors()
        .filter(|path| !path.as_os_str().is_empty())
        .map(|path| path.display().to_string())
        .collect();
    assert!(!expected.is_empty());
    expected
}

pub(super) fn assert_expanded(f: &Fixture, expected: &[String]) -> TestResult {
    let actual: Vec<_> = f
        .owner
        .view()
        .workspace
        .expanded_directories
        .iter()
        .map(|path| path.display().to_string())
        .collect();
    assert_eq!(
        normalized(json!({"expanded_directories":actual}))?,
        normalized(json!({"expanded_directories":expected}))?
    );
    Ok(())
}

pub(super) fn session(
    f: &Fixture,
    tabs: &[(usize, bool)],
    active: Option<usize>,
    groups: Value,
    expanded: &[String],
) -> Value {
    assert!(!expanded.is_empty());
    let mut expected = save_expectations::session(f, tabs, active, groups);
    expected["expanded_directories"] = json!(expanded);
    expected
}

/* WHY: HashSet由来の配列順だけを除き、他field・配列順・要素数の回帰は保持する。 */
pub(super) fn normalized(mut session: Value) -> TestResult<Value> {
    let expanded = session
        .get_mut("expanded_directories")
        .and_then(Value::as_array_mut)
        .ok_or("expanded_directories array missing")?;
    if expanded.iter().any(|entry| !entry.is_string()) {
        return Err("expanded directory is not a string".into());
    }
    expanded.sort_by(|left, right| left.as_str().cmp(&right.as_str()));
    Ok(session)
}

pub(super) fn files(f: &Fixture, settings: &Value, global: &Value, session: &Value) -> TestResult {
    let root = f.directory.path();
    assert_eq!(
        save_expectations::read(root.join("settings.json"))?,
        *settings
    );
    assert_eq!(save_expectations::read(root.join("global.json"))?, *global);
    assert_eq!(f.owner.view().settings.settings(), *settings);
    assert_eq!(f.owner.view().settings.global(), *global);
    let path = f.owner.context.store.workspace_state_path(root)?;
    assert_eq!(
        normalized(save_expectations::read(path)?)?,
        normalized(session.clone())?
    );
    assert!(f.owner.view().settings_save_error.is_none());
    Ok(())
}
