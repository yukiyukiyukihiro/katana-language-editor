use super::{Case, PathBuf, TestResult};
use serde_json::json;

pub(super) fn paths(case: &Case) -> Vec<PathBuf> {
    case.owner
        .borrow()
        .view()
        .documents
        .into_iter()
        .map(|item| item.path)
        .collect()
}

pub(super) fn initial_paths(case: &Case) -> Vec<PathBuf> {
    let expected = ["a.md", "missing.md", "b.md"]
        .map(|name| case._directory.path().join(name))
        .to_vec();
    assert_eq!(paths(case), expected);
    expected
}

pub(super) fn saved(case: &Case, expected: &[PathBuf], active: usize) -> TestResult {
    let actual: serde_json::Value = serde_json::from_slice(&std::fs::read(&case.settings)?)?;
    let tabs = serde_json::to_value(expected)?;
    assert_eq!(actual.pointer("/workspace/open_tabs"), Some(&tabs));
    assert_eq!(
        actual.pointer("/workspace/active_tab_idx"),
        Some(&json!(active))
    );
    assert_eq!(actual.pointer("/keep/opaque"), Some(&json!([7, "x"])));
    Ok(())
}
