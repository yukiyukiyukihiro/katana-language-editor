use super::{TestResult, hit_rows, search_workspace_content};
use katana_language_editor::search::workspace_content::WorkspaceContentOptions;
use std::{fs, os::unix::ffi::OsStrExt, path::Path};

pub(super) fn assert_created(path: &Path) -> TestResult {
    let path = path.to_path_buf();
    let report = search_workspace_content(
        std::slice::from_ref(&path),
        "needle",
        WorkspaceContentOptions::new(),
        1,
    )?;
    let contents = fs::read(&path)?;
    assert!(report.unreadable.is_empty());
    assert_eq!(hit_rows(&report), vec![(path.as_path(), 0, 0..6, "needle")]);
    assert_eq!(contents, b"needle\n");
    Ok(())
}

pub(super) fn assert_rejected(root: &Path, path: &Path) -> TestResult {
    let before = entries(root)?;
    assert!(before.is_empty());
    let expected = fs::read_to_string(path)
        .err()
        .ok_or("raw path read succeeded")?;
    let report = search_workspace_content(
        std::slice::from_ref(&path.to_path_buf()),
        "needle",
        WorkspaceContentOptions::new(),
        1,
    )?;
    assert!(report.hits.is_empty());
    assert_eq!(report.unreadable.len(), 1);
    let unreadable = &report.unreadable[0];
    assert_eq!(
        path.file_name().ok_or("raw name")?.as_bytes(),
        b"valid-\xff.md"
    );
    assert_eq!(
        unreadable.path.as_os_str().as_bytes(),
        path.as_os_str().as_bytes()
    );
    assert_eq!(unreadable.error.kind(), expected.kind());
    assert_eq!(unreadable.error.raw_os_error(), expected.raw_os_error());
    assert_eq!(unreadable.error.to_string(), expected.to_string());
    assert_eq!(entries(root)?, before);
    Ok(())
}

fn entries(root: &Path) -> std::io::Result<Vec<std::ffi::OsString>> {
    let mut entries = fs::read_dir(root)?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<std::io::Result<Vec<_>>>()?;
    entries.sort();
    Ok(entries)
}
