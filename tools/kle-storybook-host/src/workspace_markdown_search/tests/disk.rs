use super::{State, TestResult, assert_hit, search, with_fs};
use crate::{WorkspaceContentUnreadable, WorkspaceSearchEntry as Entry};
use std::{fs, io, path::Path};

fn assert_native_failure(failure: &WorkspaceContentUnreadable, path: &Path, error: &io::Error) {
    assert_eq!(failure.path, path);
    assert_eq!(failure.error.kind(), error.kind());
    assert_eq!(failure.error.raw_os_error(), error.raw_os_error());
    assert_eq!(failure.error.to_string(), error.to_string());
}

fn read_failure(path: &Path) -> io::Result<io::Error> {
    fs::read_to_string(path)
        .err()
        .ok_or_else(|| io::Error::other("unexpected readable path"))
}

#[test]
fn invalid_utf8_reports_actual_error_without_changing_the_file_bytes() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("bad.md", &[0xff, 0xfe])?;
        let good = fixture.write("good.md", b"needle")?;
        let error = read_failure(&path)?;
        let workspace = fixture.snapshot(&["good.md", "bad.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, "needle")?;
        assert_eq!(state.report().unreadable.len(), 1);
        assert_native_failure(&state.report().unreadable[0], &path, &error);
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(fs::read(path)?, vec![0xff, 0xfe]);
        assert_eq!(fs::read(&good)?, b"needle");
        assert_hit(&state, &good, 0, 0..6, "needle");
        assert_eq!(state.history(), &["needle"]);
        assert!(state.validation().is_none());
        Ok(())
    })
}

#[test]
fn deleted_snapshot_file_reports_native_not_found_and_retains_renamed_bytes() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("deleted.md", b"needle deleted")?;
        let workspace = fixture.snapshot(&["deleted.md"]);
        let backup = fixture.root().join("backup.txt");
        fs::rename(&path, &backup)?;
        let error = read_failure(&path)?;
        let mut state = State::default();
        search(&mut state, &workspace, "needle")?;
        assert!(state.report().hits.is_empty());
        assert_eq!(state.report().unreadable.len(), 1);
        assert_native_failure(&state.report().unreadable[0], &path, &error);
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(error.raw_os_error().is_some());
        assert_eq!(fs::read(backup)?, b"needle deleted");
        Ok(())
    })
}

#[test]
fn file_entry_pointing_to_directory_preserves_native_error_not_an_os_assumption() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.root().join("directory.md");
        fs::create_dir(&path)?;
        let error = read_failure(&path)?;
        let workspace = fixture.snapshot(&["directory.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, "needle")?;
        assert!(state.report().hits.is_empty());
        assert_eq!(state.report().unreadable.len(), 1);
        assert_native_failure(&state.report().unreadable[0], &path, &error);
        assert!(error.raw_os_error().is_some());
        Ok(())
    })
}

#[test]
fn only_snapshot_files_are_candidates_without_disk_tree_reconstruction() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("nested/selected.MARKDOWN", b"needle")?;
        fixture.write("nested/ignored.md", b"needle ignored")?;
        fixture.write("ignored.md", b"needle ignored")?;
        fixture.write("bad.txt", &[0xff])?;
        let mut workspace = fixture.snapshot(&["bad.txt"]);
        workspace.tree.push(Entry::Directory {
            path: std::path::PathBuf::new(),
            children: vec![
                Entry::Directory {
                    path: std::path::PathBuf::new(),
                    children: vec![],
                },
                Entry::File(path.clone()),
            ],
        });
        let mut state = State::default();
        search(&mut state, &workspace, "needle")?;
        assert_hit(&state, &path, 0, 0..6, "needle");
        assert!(state.report().unreadable.is_empty());
        Ok(())
    })
}

#[test]
fn sorted_markdown_search_applies_one_global_fifty_hit_limit() -> TestResult {
    with_fs(|fixture| {
        let a = fixture.write("a.MD", "needle\n".repeat(30).as_bytes())?;
        let b = fixture.write("nested/b.markdown", "needle\n".repeat(30).as_bytes())?;
        fixture.write("z.md", b"needle")?;
        let workspace = fixture.snapshot(&["z.md", "nested/b.markdown", "a.MD"]);
        let mut state = State::default();
        search(&mut state, &workspace, "needle")?;
        let rows: Vec<_> = state
            .report()
            .hits
            .iter()
            .map(|hit| (hit.path.clone(), hit.line_index, hit.byte_range.clone()))
            .collect();
        let expected: Vec<_> = (0..30)
            .map(|line| (a.clone(), line, 0..6))
            .chain((0..20).map(|line| (b.clone(), line, 0..6)))
            .collect();
        assert_eq!(rows, expected);
        assert_eq!(state.report().hits.len(), 50);
        assert!(state.report().unreadable.is_empty());
        Ok(())
    })
}
