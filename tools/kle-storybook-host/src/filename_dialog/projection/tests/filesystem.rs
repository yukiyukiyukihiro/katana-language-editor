use super::{REVISION, TestResult, event, rows, session};
use std::os::unix::ffi::OsStringExt;
use std::path::Path;

fn workspace(root: &Path) -> crate::FilenameWorkspace {
    let path = root.join(std::ffi::OsString::from_vec(b"file\xff.md".to_vec()));
    crate::FilenameWorkspace {
        root: root.to_owned(),
        tree: vec![crate::FilenameEntry::File(path)],
    }
}

#[test]
fn a_lossy_display_label_cannot_select_a_different_existing_utf8_file() -> TestResult {
    let directory = tempfile::tempdir()?;
    let displayed = directory.path().join("file\u{fffd}.md");
    std::fs::write(&displayed, b"different document")?;
    let workspace = workspace(directory.path());
    let source = session(&workspace)?;
    let raw = source.search().results()[0].clone();
    let (rows, selection) = rows::project(source.search().results(), REVISION, Some(&workspace))?;
    assert_eq!(rows[0].label, "file\u{fffd}.md");
    assert_eq!(selection.targets[0].1, raw);
    assert_ne!(raw, displayed);
    assert_eq!(
        selection.resolve_selection(&event(rows[0].target.clone()))?,
        None
    );
    assert_eq!(std::fs::read(displayed)?, b"different document");
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn an_existing_non_utf8_filename_resolves_to_its_original_raw_path() -> TestResult {
    let directory = tempfile::tempdir()?;
    let workspace = workspace(directory.path());
    let source = session(&workspace)?;
    let raw = source.search().results()[0].clone();
    std::fs::write(&raw, b"raw document")?;
    let (rows, selection) = rows::project(source.search().results(), REVISION, Some(&workspace))?;
    assert_eq!(
        selection.resolve_selection(&event(rows[0].target.clone()))?,
        Some(raw.clone())
    );
    assert_eq!(std::fs::read(raw)?, b"raw document");
    Ok(())
}
