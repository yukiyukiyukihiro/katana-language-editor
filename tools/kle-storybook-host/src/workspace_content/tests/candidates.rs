use super::{TestResult, hit_rows, with_temp_fs, write};
use crate::workspace_content::search_workspace_content;
use katana_language_editor::search::workspace_content::WorkspaceContentOptions;
use std::fs;

#[cfg(unix)]
#[path = "candidates_nonutf8.rs"]
mod candidates_nonutf8;

#[test]
fn sorts_paths_keeps_duplicates_and_never_discovers_unlisted_files() -> TestResult {
    let (report, a, b, contents) = with_temp_fs(|root| {
        let b = write(root, "z/b.MD", b"prefix needle\n")?;
        let a = write(root, "a.MARKDOWN", b"needle\n")?;
        let unlisted = write(root, "unlisted.md", b"needle unlisted\n")?;
        let report = search_workspace_content(
            &[b.clone(), a.clone(), b.clone()],
            "needle",
            WorkspaceContentOptions::new(),
            10,
        )?;
        let contents = [fs::read(&a)?, fs::read(&b)?, fs::read(&unlisted)?];
        Ok((report, a, b, contents))
    })?;
    assert!(report.unreadable.is_empty());
    assert_eq!(
        hit_rows(&report),
        vec![
            (a.as_path(), 0, 0..6, "needle"),
            (b.as_path(), 0, 7..13, "prefix needle"),
            (b.as_path(), 0, 7..13, "prefix needle"),
        ]
    );
    assert_candidate_contents(contents);
    Ok(())
}

fn assert_candidate_contents(contents: [Vec<u8>; 3]) {
    assert_eq!(
        contents,
        [
            b"needle\n".to_vec(),
            b"prefix needle\n".to_vec(),
            b"needle unlisted\n".to_vec()
        ]
    );
}

#[test]
fn ignores_non_markdown_extensions_before_reading() -> TestResult {
    let report = with_temp_fs(|root| {
        let invalid_text = write(root, "invalid.txt", &[0xff])?;
        let no_extension = write(root, "no_extension", b"needle")?;
        let missing = root.join("missing.md.bak");
        Ok(search_workspace_content(
            &[invalid_text, no_extension, missing],
            "needle",
            WorkspaceContentOptions::new(),
            10,
        )?)
    })?;
    assert!(report.hits.is_empty());
    assert!(report.unreadable.is_empty());
    Ok(())
}

#[cfg(unix)]
#[test]
fn preserves_non_utf8_candidate_paths() -> TestResult {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

    with_temp_fs(|root| {
        let path = root.join(OsStr::from_bytes(b"valid-\xff.md"));
        match fs::write(&path, b"needle\n") {
            Ok(()) => candidates_nonutf8::assert_created(&path),
            Err(error) if cfg!(target_os = "macos") && error.raw_os_error() == Some(92) => {
                candidates_nonutf8::assert_rejected(root, &path)
            }
            Err(error) => Err(error.into()),
        }
    })
}
