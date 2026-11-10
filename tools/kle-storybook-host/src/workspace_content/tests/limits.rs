use super::{TestResult, hit_rows, with_temp_fs, write};
use crate::workspace_content::search_workspace_content;
use katana_language_editor::search::{SearchError, workspace_content::WorkspaceContentOptions};

#[test]
fn limits_matches_within_a_line_but_keeps_the_full_snippet() -> TestResult {
    let (report, path) = with_temp_fs(|root| {
        let path = write(root, "a.md", b"needle needle\n")?;
        let report = search_workspace_content(
            std::slice::from_ref(&path),
            "needle",
            WorkspaceContentOptions::new(),
            1,
        )?;
        Ok((report, path))
    })?;
    assert!(report.unreadable.is_empty());
    assert_eq!(
        hit_rows(&report),
        vec![(path.as_path(), 0, 0..6, "needle needle")]
    );
    Ok(())
}

#[test]
fn shares_the_remaining_limit_across_files() -> TestResult {
    let (report, a, b) = with_temp_fs(|root| {
        let a = write(root, "a.md", b"needle\n")?;
        let b = write(root, "b.md", b"prefix needle\nneedle needle\n")?;
        let report = search_workspace_content(
            &[b.clone(), root.join("c.md"), a.clone()],
            "needle",
            WorkspaceContentOptions::new(),
            3,
        )?;
        Ok((report, a, b))
    })?;
    assert!(report.unreadable.is_empty());
    assert_eq!(
        hit_rows(&report),
        vec![
            (a.as_path(), 0, 0..6, "needle"),
            (b.as_path(), 0, 7..13, "prefix needle"),
            (b.as_path(), 1, 0..6, "needle needle"),
        ]
    );
    Ok(())
}

#[test]
fn stops_reading_at_the_exact_file_boundary() -> TestResult {
    let (report, a, b) = with_temp_fs(|root| {
        let a = write(root, "a.md", b"needle\n")?;
        let b = write(root, "b.md", b"other\nneedle\n")?;
        let report = search_workspace_content(
            &[root.join("c.md"), b.clone(), a.clone()],
            "needle",
            WorkspaceContentOptions::new(),
            2,
        )?;
        Ok((report, a, b))
    })?;
    assert!(report.unreadable.is_empty());
    assert_eq!(
        hit_rows(&report),
        vec![
            (a.as_path(), 0, 0..6, "needle"),
            (b.as_path(), 1, 0..6, "needle"),
        ]
    );
    Ok(())
}

#[test]
fn empty_regex_query_does_not_read_candidates() -> TestResult {
    let report = with_temp_fs(|root| {
        Ok(search_workspace_content(
            &[root.join("missing.md")],
            "",
            WorkspaceContentOptions::new().with_regex(true),
            5,
        )?)
    })?;
    assert!(report.hits.is_empty());
    assert!(report.unreadable.is_empty());
    Ok(())
}

#[test]
fn zero_limit_does_not_read_candidates() -> TestResult {
    let report = with_temp_fs(|root| {
        Ok(search_workspace_content(
            &[root.join("missing.md")],
            "needle",
            WorkspaceContentOptions::new(),
            0,
        )?)
    })?;
    assert!(report.hits.is_empty());
    assert!(report.unreadable.is_empty());
    Ok(())
}

#[test]
fn invalid_regex_is_an_error_even_with_zero_limit() -> TestResult {
    let (normal, zero) = with_temp_fs(|root| {
        let path = root.join("missing.md");
        let options = WorkspaceContentOptions::new().with_regex(true);
        Ok((
            search_workspace_content(std::slice::from_ref(&path), "[", options, 5),
            search_workspace_content(std::slice::from_ref(&path), "[", options, 0),
        ))
    })?;
    assert!(matches!(normal, Err(SearchError::Regex(_))));
    assert!(matches!(zero, Err(SearchError::Regex(_))));
    Ok(())
}
