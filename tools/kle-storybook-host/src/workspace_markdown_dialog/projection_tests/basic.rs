use super::super::{
    WorkspaceMarkdownDialogSession, WorkspaceMarkdownResultSelection,
    WorkspaceMarkdownSelectionError,
};
use super::support::{Fixture, Support, TestResult};
use katana_ui_core::egui::text_command_surface::KucDialogTarget;

const FIRST_RESULT: usize = 0;
const SECOND_LINE_INDEX: usize = 1;
const LINE_LABEL: &str = "Ln 2";
const HIGHLIGHT_START: usize = 4;
const HIGHLIGHT_END: usize = 19;

#[test]
fn projects_search_rows_with_opaque_raw_path_line_targets() -> TestResult {
    let fixture = Fixture::new("first\n前 日本語⭐️ 後\n")?;
    let mut session = WorkspaceMarkdownDialogSession::default();
    session.apply_input_frame(
        &[Support::query("日本語⭐️")],
        Support::REVISION,
        Some(&fixture.snapshot),
    )?;
    ProjectionAssertions::assert_projected_row(&mut session, &fixture)?;
    Ok(())
}

struct ProjectionAssertions;

impl ProjectionAssertions {
    fn assert_projected_row(
        session: &mut WorkspaceMarkdownDialogSession,
        fixture: &Fixture,
    ) -> TestResult {
        let mut projection = Support::project(session, fixture)?;
        assert_eq!(
            projection.mode.target,
            KucDialogTarget::from_opaque_bytes(b"markdown-content")
        );
        assert_eq!(projection.mode.query, "日本語⭐️");
        assert!(projection.mode.searched);
        Support::assert_labels(&projection.mode);
        assert!(projection.mode.history.is_empty());
        assert!(projection.history.is_none());
        let row = &mut projection.mode.results[FIRST_RESULT];
        assert_eq!(row.label, "raw-name.md");
        assert_eq!(row.auxiliary_label.as_deref(), Some(LINE_LABEL));
        row.label = "caller display text".into();
        assert_eq!(row.snippet.as_deref(), Some("前 日本語⭐️ 後"));
        assert_eq!(row.highlights, vec![(HIGHLIGHT_START, HIGHLIGHT_END)]);
        assert_eq!(
            projection.results.resolve_selection(
                &Support::selected(Support::REVISION, Support::row_mode(), row.target.clone(),),
                Support::REVISION,
            )?,
            (fixture.path.clone(), SECOND_LINE_INDEX)
        );
        Ok(())
    }

    fn assert_rejected_targets(
        results: &WorkspaceMarkdownResultSelection,
        target: KucDialogTarget,
    ) {
        assert!(matches!(
            results.resolve_selection(
                &Support::selected(
                    Support::REVISION,
                    KucDialogTarget::from_opaque_bytes(b"other"),
                    target,
                ),
                Support::REVISION
            ),
            Err(WorkspaceMarkdownSelectionError::UnknownMode)
        ));
        assert!(matches!(
            results.resolve_selection(
                &Support::selected(
                    Support::REVISION,
                    Support::row_mode(),
                    KucDialogTarget::from_opaque_bytes(b"unknown"),
                ),
                Support::REVISION
            ),
            Err(WorkspaceMarkdownSelectionError::UnknownTarget)
        ));
    }
}

#[test]
fn rejects_stale_revision_wrong_mode_and_unknown_target() -> TestResult {
    let fixture = Fixture::new("needle")?;
    let mut session = WorkspaceMarkdownDialogSession::default();
    session.apply_input_frame(
        &[Support::query("needle")],
        Support::REVISION,
        Some(&fixture.snapshot),
    )?;
    let projection = session.project_mode(
        Support::REVISION,
        Support::labels(),
        Some(&fixture.snapshot),
    )?;
    let target = projection.mode.results[FIRST_RESULT].target.clone();
    assert!(matches!(
        projection.results.resolve_selection(
            &Support::selected(Support::STALE_REVISION, Support::row_mode(), target.clone(),),
            Support::REVISION
        ),
        Err(WorkspaceMarkdownSelectionError::StaleRevision { .. })
    ));
    ProjectionAssertions::assert_rejected_targets(&projection.results, target);
    Ok(())
}

#[test]
fn attaches_existing_history_only_when_query_is_empty() -> TestResult {
    let fixture = Fixture::new("needle")?;
    let mut session = WorkspaceMarkdownDialogSession::default();
    session.apply_input_frame(
        &[Support::query("needle")],
        Support::REVISION,
        Some(&fixture.snapshot),
    )?;
    session.apply_input_frame(
        &[Support::query("")],
        Support::REVISION,
        Some(&fixture.snapshot),
    )?;
    let projection = session.project_mode(
        Support::REVISION,
        Support::labels(),
        Some(&fixture.snapshot),
    )?;
    assert_eq!(projection.mode.query, "");
    assert!(!projection.mode.searched);
    assert_eq!(projection.mode.history.len(), 1);
    assert!(projection.history.is_some());
    assert_eq!(projection.mode.history[FIRST_RESULT].label, "needle");
    assert!(projection.mode.results.is_empty());
    Ok(())
}
