#![cfg(test)]

use super::super::TestResult;
use std::path::{Path, PathBuf};

pub(super) type DiskSnapshot = Vec<(PathBuf, Vec<u8>)>;

pub(super) fn snapshot(root: &Path) -> TestResult<DiskSnapshot> {
    let mut files = Vec::new();
    collect(root, &mut files)?;
    files.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(files)
}

fn collect(root: &Path, files: &mut Vec<(PathBuf, Vec<u8>)>) -> TestResult {
    for entry in std::fs::read_dir(root)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, files)?;
        } else {
            files.push((path.clone(), std::fs::read(path)?));
        }
    }
    Ok(())
}

pub(super) fn assert_unchanged(
    scenario: &super::super::Scenario,
    expected: &[(PathBuf, Vec<u8>)],
) -> TestResult {
    let root = scenario.path.parent().ok_or("fixture root missing")?;
    assert_eq!(snapshot(root)?, expected);
    Ok(())
}

pub(super) fn assert_active_body(scenario: &super::super::Scenario, path: &Path) -> TestResult {
    let owner = scenario.owner.borrow();
    let view = owner.view();
    let crate::ActiveDocumentView::Text {
        path: active,
        state,
    } = &view.active
    else {
        return Err("active document is not loaded text".into());
    };
    assert_eq!(active, path);
    assert_eq!(state.text.as_bytes(), std::fs::read(path)?.as_slice());
    Ok(())
}
