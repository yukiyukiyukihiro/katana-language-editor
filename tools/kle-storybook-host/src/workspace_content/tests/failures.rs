use super::{TestResult, WorkspaceContentSearchReport, hit_rows, with_temp_fs, write};
use crate::workspace_content::search_workspace_content;
use katana_language_editor::search::workspace_content::WorkspaceContentOptions;
use std::{fs, io, path::Path};

#[test]
fn skips_invalid_utf8_and_deleted_files_but_reports_typed_errors_in_path_order() -> TestResult {
    let (report, bad, deleted, good, contents) = with_temp_fs(|root| {
        let bad = write(root, "a.md", &[0xff])?;
        let deleted = write(root, "b.md", b"needle deleted\n")?;
        let backup = root.join("removed.txt");
        fs::rename(&deleted, &backup)?;
        let good = write(root, "c.markdown", b"needle\n")?;
        let report = search_workspace_content(
            &[good.clone(), deleted.clone(), bad.clone()],
            "needle",
            WorkspaceContentOptions::new(),
            1,
        )?;
        let contents = [fs::read(&bad)?, fs::read(&backup)?, fs::read(&good)?];
        Ok((report, bad, deleted, good, contents))
    })?;
    assert_read_failures(&report, &bad, &deleted);
    assert_eq!(hit_rows(&report), vec![(good.as_path(), 0, 0..6, "needle")]);
    assert_eq!(
        contents,
        [
            vec![0xff],
            b"needle deleted\n".to_vec(),
            b"needle\n".to_vec()
        ]
    );
    Ok(())
}

fn assert_read_failures(report: &WorkspaceContentSearchReport, bad: &Path, deleted: &Path) {
    let errors: Vec<_> = report
        .unreadable
        .iter()
        .map(|failure| (failure.path.as_path(), failure.error.kind()))
        .collect();
    assert_eq!(
        errors,
        vec![
            (bad, io::ErrorKind::InvalidData),
            (deleted, io::ErrorKind::NotFound),
        ]
    );
}

#[test]
fn retains_the_native_directory_error_without_assuming_its_os_kind() -> TestResult {
    let (report, path, native_error) = with_temp_fs(|root| {
        let path = root.join("directory.md");
        fs::create_dir(&path)?;
        let native_error = fs::read_to_string(&path).err().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "directory unexpectedly readable",
            )
        })?;
        let report = search_workspace_content(
            std::slice::from_ref(&path),
            "needle",
            WorkspaceContentOptions::new(),
            5,
        )?;
        Ok((report, path, native_error))
    })?;
    assert_directory_error(&report, &path, &native_error);
    Ok(())
}

fn assert_directory_error(
    report: &WorkspaceContentSearchReport,
    path: &Path,
    native_error: &io::Error,
) {
    assert!(report.hits.is_empty());
    let errors: Vec<_> = report
        .unreadable
        .iter()
        .map(|failure| {
            (
                failure.path.as_path(),
                failure.error.kind(),
                failure.error.raw_os_error(),
            )
        })
        .collect();
    assert_eq!(
        errors,
        vec![(path, native_error.kind(), native_error.raw_os_error())]
    );
    assert!(native_error.raw_os_error().is_some());
}
