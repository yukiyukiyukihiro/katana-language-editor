use super::TestResult;
use crate::workspace_search::{
    WorkspaceScanOptions, WorkspaceSearchEntry as Entry, WorkspaceSearchScanner,
};
use std::fs;
use std::io;
use std::path::Path;

fn options(extensions: &[&str], depth: usize) -> WorkspaceScanOptions {
    WorkspaceScanOptions {
        ignored_directories: vec![],
        max_depth: depth,
        visible_extensions: extensions.iter().map(|value| (*value).to_owned()).collect(),
        extensionless_excludes: vec![],
        ..WorkspaceScanOptions::default()
    }
}

fn names(tree: &[Entry]) -> TestResult<Vec<String>> {
    tree.iter().map(name).collect()
}

fn name(entry: &Entry) -> TestResult<String> {
    match entry {
        Entry::File(path) => path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "file entry has no name").into()
            }),
        Entry::Directory { children, .. } => Ok(format!("dir:{}", names(children)?.join(","))),
    }
}

fn write(root: &Path, filename: &str) -> TestResult {
    fs::write(root.join(filename), "x")?;
    Ok(())
}

#[test]
fn scans_natural_sorted_directory_first_and_depth_limited() -> TestResult {
    let temp = tempfile::tempdir()?;
    for name in ["f10.md", "f2.md"] {
        write(temp.path(), name)?;
    }
    let nested = temp.path().join("folder");
    fs::create_dir(&nested)?;
    write(&nested, "inside.md")?;
    let result = WorkspaceSearchScanner::scan(temp.path(), &options(&["md"], 2))?;
    assert_eq!(names(&result.tree)?, ["dir:inside.md", "f2.md", "f10.md"]);
    let shallow = WorkspaceSearchScanner::scan(temp.path(), &options(&["md"], 1))?;
    assert_eq!(names(&shallow.tree)?, ["f2.md", "f10.md"]);
    Ok(())
}

#[test]
fn root_read_error_is_returned_and_pre_cancelled_scan_is_empty() -> TestResult {
    let temp = tempfile::tempdir()?;
    assert!(
        WorkspaceSearchScanner::scan(&temp.path().join("missing"), &options(&["md"], 3)).is_err()
    );
    let config = options(&["md"], 3);
    config
        .cancel_token
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        WorkspaceSearchScanner::scan(temp.path(), &config)?
            .tree
            .is_empty()
    );
    Ok(())
}

#[test]
fn retains_configured_empty_directory_and_unicode_names() -> TestResult {
    let temp = tempfile::tempdir()?;
    let empty = temp.path().join("空⭐️");
    fs::create_dir(&empty)?;
    write(temp.path(), "日本語.md")?;
    write(temp.path(), "emoji⭐️.md")?;
    let mut config = options(&["md"], 4);
    config.in_memory_dirs.insert(empty);
    let result = WorkspaceSearchScanner::scan(temp.path(), &config)?;
    assert_eq!(names(&result.tree)?, ["dir:", "emoji⭐️.md", "日本語.md"]);
    Ok(())
}

#[test]
fn preserves_sibling_and_configured_empty_directory_paths() -> TestResult {
    let temp = tempfile::tempdir()?;
    let first = temp.path().join("sibling-a");
    let second = temp.path().join("sibling-b");
    let empty = temp.path().join("empty");
    fs::create_dir(&first)?;
    fs::create_dir(&second)?;
    fs::create_dir(&empty)?;
    write(&first, "first.md")?;
    write(&second, "second.md")?;
    let mut config = options(&["md"], 4);
    config.in_memory_dirs.insert(empty.clone());

    let result = WorkspaceSearchScanner::scan(temp.path(), &config)?;
    let paths = result
        .tree
        .iter()
        .filter_map(Entry::directory_path)
        .collect::<Vec<_>>();
    assert_eq!(
        paths,
        vec![empty.as_path(), first.as_path(), second.as_path()]
    );
    assert_ne!(paths[1], paths[2]);
    assert_eq!(paths[0], empty.as_path());
    Ok(())
}

#[cfg(unix)]
#[test]
fn follows_directory_symlinks_but_stops_cycles_at_the_reference_depth_limit() -> TestResult {
    let root = tempfile::tempdir()?;
    let external = tempfile::tempdir()?;
    write(external.path(), "outside.md")?;
    std::os::unix::fs::symlink(external.path(), root.path().join("link"))?;
    std::os::unix::fs::symlink(root.path(), external.path().join("cycle"))?;
    let result = WorkspaceSearchScanner::scan(root.path(), &options(&["md"], 2))?;
    assert_eq!(names(&result.tree)?, ["dir:outside.md"]);
    assert!(external.path().join("outside.md").exists());
    Ok(())
}
