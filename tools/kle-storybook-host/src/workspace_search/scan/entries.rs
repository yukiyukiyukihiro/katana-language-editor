use super::options::WorkspaceScanOptions;
use super::ordering::{ScannedEntry, compare_entries};
use crate::WorkspaceSearchSnapshot;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

pub struct WorkspaceSearchScanner;

impl WorkspaceSearchScanner {
    pub fn scan(
        root: &Path,
        options: &WorkspaceScanOptions,
    ) -> io::Result<WorkspaceSearchSnapshot> {
        let tree = scan_directory(root, options, 0, true)?
            .into_iter()
            .map(ScannedEntry::into_public)
            .collect();
        Ok(WorkspaceSearchSnapshot {
            root: root.to_path_buf(),
            tree,
        })
    }
}

fn scan_directory(
    directory: &Path,
    options: &WorkspaceScanOptions,
    depth: usize,
    is_root: bool,
) -> io::Result<Vec<ScannedEntry>> {
    if depth >= options.max_depth || cancelled(options) {
        return Ok(Vec::new());
    }
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if is_root => return Err(error),
        /* WHY: 原本の process_dir と同じく、子の読取失敗では他の検索結果を残す。 */
        Err(error) => {
            tracing::warn!(?directory, %error, "unreadable workspace subdirectory");
            return Ok(Vec::new());
        }
    };
    scan_readable_entries(directory, options, depth, entries)
}

fn scan_readable_entries(
    directory: &Path,
    options: &WorkspaceScanOptions,
    depth: usize,
    entries: fs::ReadDir,
) -> io::Result<Vec<ScannedEntry>> {
    let mut result: Vec<ScannedEntry> = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                tracing::warn!(?directory, %error, "unreadable directory entry");
                continue;
            }
        };
        if let Some(item) = scan_entry(entry, options, depth)? {
            result.push(item);
        }
    }
    result.sort_by(compare_entries);
    Ok(result)
}

fn scan_entry(
    entry: fs::DirEntry,
    options: &WorkspaceScanOptions,
    depth: usize,
) -> io::Result<Option<ScannedEntry>> {
    if cancelled(options) {
        return Ok(None);
    }
    let file_name = entry.file_name();
    let Some(name) = accepted_name(&file_name, &options.ignored_directories) else {
        return Ok(None);
    };
    let path = entry.path();
    if path.is_dir() {
        scan_subdirectory(path, options, depth)
    } else {
        Ok(visible_file(path, name, options))
    }
}

fn accepted_name<'a>(name: &'a OsStr, ignored: &[String]) -> Option<&'a str> {
    let name = name.to_str()?;
    (!ignored.iter().any(|ignored| ignored == name)).then_some(name)
}

fn scan_subdirectory(
    path: PathBuf,
    options: &WorkspaceScanOptions,
    depth: usize,
) -> io::Result<Option<ScannedEntry>> {
    let children = scan_directory(&path, options, depth + 1, false)?;
    Ok(
        (has_visible_files(&children) || options.in_memory_dirs.contains(&path))
            .then_some(ScannedEntry::Directory { path, children }),
    )
}

fn visible_file(path: PathBuf, name: &str, options: &WorkspaceScanOptions) -> Option<ScannedEntry> {
    let extension = path.extension().and_then(|value| value.to_str());
    let visible = match extension {
        Some(extension) => options
            .visible_extensions
            .iter()
            .any(|item| item.eq_ignore_ascii_case(extension)),
        None => {
            options.visible_extensions.iter().any(String::is_empty)
                && !options
                    .extensionless_excludes
                    .iter()
                    .any(|excluded| excluded == name)
        }
    };
    visible.then_some(ScannedEntry::File(path))
}

fn has_visible_files(entries: &[ScannedEntry]) -> bool {
    entries.iter().any(|entry| match entry {
        ScannedEntry::File(_) => true,
        ScannedEntry::Directory { children, .. } => has_visible_files(children),
    })
}

fn cancelled(options: &WorkspaceScanOptions) -> bool {
    options.cancel_token.load(Ordering::Relaxed)
}

#[cfg(test)]
mod name_tests {
    use super::accepted_name;

    #[test]
    fn only_the_root_read_failure_aborts_search() -> std::io::Result<()> {
        let directory = tempfile::tempdir()?;
        let missing = directory.path().join("gone");
        let mut options = super::WorkspaceScanOptions::default();
        assert!(super::WorkspaceSearchScanner::scan(&missing, &options).is_err());
        assert!(super::scan_subdirectory(missing.clone(), &options, 0)?.is_none());
        options.in_memory_dirs.insert(missing.clone());
        assert!(matches!(
            super::scan_subdirectory(missing, &options, 0)?,
            Some(super::ScannedEntry::Directory { children, .. }) if children.is_empty()
        ));
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn rejects_non_utf8_name() {
        use std::os::unix::ffi::OsStrExt;
        let name = std::ffi::OsStr::from_bytes(b"invalid-\xff.md");
        assert_eq!(accepted_name(name, &[]), None);
    }

    #[cfg(windows)]
    #[test]
    fn rejects_unpaired_utf16_name() {
        use std::os::windows::ffi::OsStringExt;
        let name = std::ffi::OsString::from_wide(&[0xD800]);
        assert_eq!(accepted_name(&name, &[]), None);
    }

    #[test]
    fn rejects_ignored_name_and_accepts_other_utf8_name() {
        let ignored = vec!["ignored.md".to_owned()];
        assert_eq!(
            accepted_name(std::ffi::OsStr::new("ignored.md"), &ignored),
            None
        );
        assert_eq!(
            accepted_name(std::ffi::OsStr::new("keep.md"), &ignored),
            Some("keep.md")
        );
    }
}
