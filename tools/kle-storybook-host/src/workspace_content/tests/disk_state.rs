use super::{TestResult, WorkspaceContentSearchReport, hit_rows, with_temp_fs, write};
use crate::{DocumentState, FunctionalEditorHost, workspace_content::search_workspace_content};
use katana_language_editor::{
    editing::ByteSelection, search::workspace_content::WorkspaceContentOptions,
};
use std::{fs, path::Path};

#[test]
fn reports_exact_japanese_vs16_byte_ranges_without_changing_disk_bytes() -> TestResult {
    let (report, path, contents) = with_temp_fs(|root| {
        let path = write(
            root,
            "doc.markdown",
            "intro\r\n日本語⭐️ needle\r\n".as_bytes(),
        )?;
        let report = search_workspace_content(
            std::slice::from_ref(&path),
            "⭐️",
            WorkspaceContentOptions::new(),
            5,
        )?;
        let contents = fs::read(&path)?;
        Ok((report, path, contents))
    })?;
    assert!(report.unreadable.is_empty());
    assert_eq!(
        hit_rows(&report),
        vec![(path.as_path(), 1, 9..15, "日本語⭐️ needle")]
    );
    assert_eq!(contents, "intro\r\n日本語⭐️ needle\r\n".as_bytes());
    Ok(())
}

#[test]
fn searches_current_disk_not_the_retained_file_backed_snapshot() -> TestResult {
    let (disk, buffer, path, before, after, contents) = with_temp_fs(|root| {
        let path = write(root, "doc.md", b"bufferword\n")?;
        let host = FunctionalEditorHost::with_file(&path, false)?;
        let before = host.state();
        /* WHY: 公開非UI setterがないため、未保存編集でなく保持snapshotとdisk変更との差を検査する。 */
        fs::write(&path, b"diskword\n")?;
        let disk = search_snapshot_path(&path, "diskword")?;
        let buffer = search_snapshot_path(&path, "bufferword")?;
        let after = host.state();
        let contents = fs::read(&path)?;
        Ok((disk, buffer, path, before, after, contents))
    })?;
    let expected_state = retained_state();
    assert_eq!(before, expected_state);
    assert_eq!(after, expected_state);
    assert!(disk.unreadable.is_empty());
    assert_eq!(hit_rows(&disk), vec![(path.as_path(), 0, 0..8, "diskword")]);
    assert!(buffer.hits.is_empty());
    assert!(buffer.unreadable.is_empty());
    assert_eq!(contents, b"diskword\n");
    Ok(())
}

fn search_snapshot_path(path: &Path, query: &str) -> TestResult<WorkspaceContentSearchReport> {
    Ok(search_workspace_content(
        &[path.to_path_buf()],
        query,
        WorkspaceContentOptions::new(),
        5,
    )?)
}

fn retained_state() -> DocumentState {
    DocumentState {
        text: "bufferword\n".to_owned(),
        selection: ByteSelection::new(11, 11),
        revision: 1,
        read_only: false,
        dirty: false,
        undo_len: 0,
        redo_len: 0,
    }
}
