use super::TestResult;
use crate::workspace_search::{
    WorkspaceScanOptions, WorkspaceSearchEntry as Entry, WorkspaceSearchScanner,
};
use std::fs;

fn create(root: &std::path::Path, name: &str) -> TestResult {
    fs::write(root.join(name), "content")?;
    Ok(())
}

fn file_names(tree: &[Entry]) -> Vec<String> {
    tree.iter()
        .filter_map(|entry| match entry {
            Entry::File(path) => path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned()),
            Entry::Directory { .. } => None,
        })
        .collect()
}

#[test]
fn defaults_match_reference() {
    let defaults = WorkspaceScanOptions::default();
    assert_eq!(defaults.max_depth, 10);
    assert_eq!(
        defaults.ignored_directories,
        [
            ".git",
            ".terraform",
            "node_modules",
            "target",
            ".idea",
            ".vscode"
        ]
    );
    assert_eq!(defaults.visible_extensions, ["md", "markdown", "txt"]);
    assert_eq!(defaults.extensionless_excludes, ["LICENSE", "Justfile"]);
}

#[test]
fn filters_apply_to_entries() -> TestResult {
    let root = tempfile::tempdir()?;
    populate_filter_entries(root.path())?;
    let config = filter_options();
    let snapshot = WorkspaceSearchScanner::scan(root.path(), &config)?;
    assert_eq!(
        file_names(&snapshot.tree),
        [".hidden", "keep.md", "literal.md", "uppercase.MD"]
    );
    assert_eq!(
        snapshot
            .tree
            .iter()
            .filter(|entry| matches!(entry, Entry::Directory { .. }))
            .count(),
        1
    );
    Ok(())
}

fn populate_filter_entries(root: &std::path::Path) -> TestResult {
    for name in [
        "keep.md",
        "uppercase.MD",
        "skip.bin",
        "LICENSE",
        ".hidden",
        "literal.md",
        "ignored.txt",
    ] {
        create(root, name)?;
    }
    for directory in ["ignored.md", "visible"] {
        fs::create_dir(root.join(directory))?;
        create(&root.join(directory), "nested.md")?;
    }
    Ok(())
}

fn filter_options() -> WorkspaceScanOptions {
    let defaults = WorkspaceScanOptions::default();
    WorkspaceScanOptions {
        ignored_directories: vec![
            "ignored.md".into(),
            "ignored.txt".into(),
            "literal*.md".into(),
        ],
        visible_extensions: vec!["md".into(), "".into()],
        extensionless_excludes: vec!["LICENSE".into()],
        ..defaults
    }
}

#[cfg(target_os = "linux")]
#[test]
fn skips_non_utf8_entry_names() -> TestResult {
    use std::os::unix::ffi::OsStrExt;
    let root = tempfile::tempdir()?;
    let raw = std::ffi::OsStr::from_bytes(b"invalid-\xff.md");
    fs::write(root.path().join(raw), "x")?;
    let result = WorkspaceSearchScanner::scan(root.path(), &WorkspaceScanOptions::default())?;
    assert!(result.tree.is_empty());
    Ok(())
}
