use crate::WorkspaceSaveInput;
use std::path::{Path, PathBuf};

#[test]
fn d19_relative_raw_parents_preserve_spelling_without_empty_parent() {
    let mut workspace = WorkspaceSaveInput::default();
    super::super::expand_ancestors(Path::new("a/./b/file.md"), &mut workspace);
    let mut raw = workspace
        .expanded_directories
        .iter()
        .map(|path| path.as_os_str().to_owned())
        .collect::<Vec<_>>();
    raw.sort();
    let mut expected = [PathBuf::from("a/./b"), PathBuf::from("a")]
        .into_iter()
        .map(|path| path.into_os_string())
        .collect::<Vec<_>>();
    expected.sort();
    assert_eq!(raw, expected);
    assert!(!workspace.expanded_directories.contains(Path::new("")));
}
