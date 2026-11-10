use super::super::history::{
    WorkspaceMarkdownHistoryError as HistoryError, WorkspaceMarkdownHistoryOutcome,
};
use super::{Fixture, REVISION, Session, TestResult, event, mode, seeded, selected};
use crate::WorkspaceContentOptions;
use katana_ui_core::egui::text_command_surface::{
    KucDialogTarget, SelectionDialogEvent, SelectionDialogOperation,
};

type HitSnapshot = (std::path::PathBuf, usize, std::ops::Range<usize>, String);
const UNKNOWN_TARGET_CASE: usize = 3;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct SearchSnapshot {
    query: String,
    options: WorkspaceContentOptions,
    hits: Vec<HitSnapshot>,
    validation: Option<String>,
}

pub(super) fn search_snapshot(session: &Session) -> SearchSnapshot {
    SearchSnapshot {
        query: session.query().to_owned(),
        options: session.options(),
        hits: session
            .search()
            .report()
            .hits
            .iter()
            .map(|hit| {
                (
                    hit.path.clone(),
                    hit.line_index,
                    hit.byte_range.clone(),
                    hit.snippet.clone(),
                )
            })
            .collect(),
        validation: session.search().validation().map(ToString::to_string),
    }
}

fn invalid_events(target: KucDialogTarget) -> Vec<SelectionDialogEvent> {
    vec![
        SelectionDialogEvent {
            revision: REVISION - 1,
            ..selected(target.clone())
        },
        SelectionDialogEvent {
            revision: REVISION + 1,
            ..selected(target.clone())
        },
        event(SelectionDialogOperation::HistorySelected {
            mode: KucDialogTarget::from_opaque_bytes(b"filename"),
            target,
        }),
        selected(KucDialogTarget::from_opaque_bytes(b"unknown-history")),
        event(SelectionDialogOperation::QueryChanged {
            mode: mode(),
            value: "changed".into(),
        }),
        event(SelectionDialogOperation::Cancelled),
    ]
}

#[test]
fn invalid_events_reject_before_query_options_results_or_history_change() -> TestResult {
    let fixture = Fixture::new("alpha beta 日本語⭐️")?;
    let mut session = seeded(&fixture)?;
    let (rows, actions) = session.project_history(REVISION)?.into_parts();
    let before = search_snapshot(&session);
    let history = session.search().history().to_vec();
    for (index, invalid) in invalid_events(rows[0].target.clone())
        .into_iter()
        .enumerate()
    {
        let result =
            session.apply_history_event(&invalid, &actions, REVISION, Some(&fixture.snapshot));
        assert_expected_error(index, result);
        assert_eq!(search_snapshot(&session), before);
        assert_eq!(session.search().history(), history);
    }
    Ok(())
}

fn assert_expected_error(
    index: usize,
    result: Result<WorkspaceMarkdownHistoryOutcome, HistoryError>,
) {
    let expected = match index {
        0 | 1 => matches!(result, Err(HistoryError::StaleRevision { .. })),
        2 => matches!(result, Err(HistoryError::UnknownMode)),
        UNKNOWN_TARGET_CASE => matches!(result, Err(HistoryError::UnknownTarget)),
        _ => matches!(result, Err(HistoryError::UnsupportedOperation)),
    };
    assert!(expected);
}

#[test]
fn map_and_event_generations_cannot_be_rebound_to_a_new_projection() -> TestResult {
    let fixture = Fixture::new("alpha beta 日本語⭐️")?;
    let mut session = seeded(&fixture)?;
    let (old_rows, old_actions) = session.project_history(REVISION)?.into_parts();
    let (_, new_actions) = session.project_history(REVISION + 1)?.into_parts();
    let before = search_snapshot(&session);
    let mut next_event = selected(old_rows[0].target.clone());
    next_event.revision = REVISION + 1;
    let stale = session.apply_history_event(
        &next_event,
        &old_actions,
        REVISION + 1,
        Some(&fixture.snapshot),
    );
    assert!(matches!(stale, Err(HistoryError::StaleRevision { .. })));
    let unknown = session.apply_history_event(
        &next_event,
        &new_actions,
        REVISION + 1,
        Some(&fixture.snapshot),
    );
    assert!(matches!(unknown, Err(HistoryError::UnknownTarget)));
    assert_eq!(search_snapshot(&session), before);
    Ok(())
}
