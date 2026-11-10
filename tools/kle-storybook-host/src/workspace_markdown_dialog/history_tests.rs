use super::tests::fixture::{Fixture, REVISION, event, mode, option, query, submit};
use super::{WorkspaceMarkdownDialogSession as Session, history::WorkspaceMarkdownHistoryOutcome};
use crate::WorkspaceMarkdownSearchOutcome;
use katana_ui_core::egui::text_command_surface::{KucDialogTarget, SelectionDialogOperation};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
const HISTORY_CAPACITY: usize = 10;
const TERMS_TO_EXCEED_HISTORY_CAPACITY: usize = HISTORY_CAPACITY + 1;

mod rejected;
mod root;

fn seeded(fixture: &Fixture) -> TestResult<Session> {
    let mut session = Session::default();
    for term in ["alpha", "beta", "日本語⭐️"] {
        session.apply_input_frame(&[query(term)], REVISION, Some(&fixture.snapshot))?;
    }
    Ok(session)
}

fn selected(
    target: KucDialogTarget,
) -> katana_ui_core::egui::text_command_surface::SelectionDialogEvent {
    event(SelectionDialogOperation::HistorySelected {
        mode: mode(),
        target,
    })
}

#[test]
fn projected_history_preserves_raw_terms_order_and_the_existing_limit() -> TestResult {
    let fixture = Fixture::new("日本語⭐️")?;
    let mut session = Session::default();
    seed_numbered_terms(&mut session, &fixture)?;
    let (rows, _) = session.project_history(REVISION)?.into_parts();
    assert_eq!(
        rows[0].target,
        KucDialogTarget::from_opaque_bytes(b"markdown-history\0\0\0\0\0\0\0\x07\0\0\0\0\0\0\0\0")
    );
    let expected: Vec<_> = (1..=HISTORY_CAPACITY)
        .rev()
        .map(|index| format!("term-{index}"))
        .collect();
    assert_eq!(
        rows.iter().map(|row| row.label.clone()).collect::<Vec<_>>(),
        expected
    );
    assert_raw_term(&mut session, &fixture)
}

fn seed_numbered_terms(session: &mut Session, fixture: &Fixture) -> TestResult {
    for index in 0..TERMS_TO_EXCEED_HISTORY_CAPACITY {
        session.apply_input_frame(
            &[query(&format!("term-{index}"))],
            REVISION,
            Some(&fixture.snapshot),
        )?;
    }
    Ok(())
}

fn assert_raw_term(session: &mut Session, fixture: &Fixture) -> TestResult {
    let raw = "  日本語⭐️  ";
    session.apply_input_frame(&[query(raw)], REVISION, Some(&fixture.snapshot))?;
    let (rows, _) = session.project_history(REVISION)?.into_parts();
    assert_eq!(rows.len(), HISTORY_CAPACITY);
    assert_eq!(rows[0].label, raw);
    assert_eq!(rows[0].snippet, None);
    assert!(rows[0].highlights.is_empty());
    Ok(())
}

#[test]
fn history_selection_uses_the_original_term_and_forces_same_key_disk_search() -> TestResult {
    let fixture = Fixture::new("日本語⭐️")?;
    let mut session = seeded(&fixture)?;
    let (mut rows, actions) = session.project_history(REVISION)?.into_parts();
    rows[0].label = "display label is not a search query".into();
    std::fs::write(&fixture.path, "first\n日本語⭐️\n")?;
    let outcome = session.apply_history_event(
        &selected(rows[0].target.clone()),
        &actions,
        REVISION,
        Some(&fixture.snapshot),
    )?;
    assert_eq!(
        outcome,
        WorkspaceMarkdownHistoryOutcome::Selected(WorkspaceMarkdownSearchOutcome::Recomputed)
    );
    assert_eq!(session.query(), "日本語⭐️");
    assert_eq!(session.search().report().hits.len(), 1);
    let hit = &session.search().report().hits[0];
    assert_eq!(hit.path, fixture.path);
    assert_eq!(hit.line_index, 1);
    assert_eq!(hit.byte_range, 0..15);
    assert_eq!(session.search().history(), &["日本語⭐️", "beta", "alpha"]);
    Ok(())
}

#[test]
fn deleting_and_clearing_history_preserves_query_results_and_cache() -> TestResult {
    let fixture = Fixture::new("alpha beta 日本語⭐️")?;
    let mut session = seeded(&fixture)?;
    let (rows, actions) = session.project_history(REVISION)?.into_parts();
    let before = rejected::search_snapshot(&session);
    let delete = event(SelectionDialogOperation::HistoryDeleted {
        mode: mode(),
        target: rows[1].target.clone(),
    });
    assert_eq!(
        session.apply_history_event(&delete, &actions, REVISION, Some(&fixture.snapshot))?,
        WorkspaceMarkdownHistoryOutcome::Removed
    );
    assert_eq!(session.search().history(), &["日本語⭐️", "alpha"]);
    assert_eq!(rejected::search_snapshot(&session), before);
    assert_clear_preserves_search(&mut session, &actions, &fixture, &before)
}

fn assert_clear_preserves_search(
    session: &mut Session,
    actions: &super::history::WorkspaceMarkdownHistoryActions,
    fixture: &Fixture,
    before: &rejected::SearchSnapshot,
) -> TestResult {
    let clear = event(SelectionDialogOperation::HistoryCleared { mode: mode() });
    assert_eq!(
        session.apply_history_event(&clear, actions, REVISION, Some(&fixture.snapshot))?,
        WorkspaceMarkdownHistoryOutcome::Cleared
    );
    assert!(session.search().history().is_empty());
    assert_eq!(&rejected::search_snapshot(session), before);
    std::fs::write(&fixture.path, "changed")?;
    assert_eq!(
        session.apply_input_frame(&[submit()], REVISION, Some(&fixture.snapshot))?,
        WorkspaceMarkdownSearchOutcome::Unchanged
    );
    assert_eq!(&rejected::search_snapshot(session), before);
    Ok(())
}

#[test]
fn selecting_an_invalid_regex_retains_typed_validation_and_raw_history() -> TestResult {
    let fixture = Fixture::new("alpha")?;
    let mut session = Session::default();
    let regex = crate::search_dialog_option::SearchDialogOption::UseRegex;
    session.apply_input_frame(
        &[option(regex, true), query("[")],
        REVISION,
        Some(&fixture.snapshot),
    )?;
    let (rows, actions) = session.project_history(REVISION)?.into_parts();
    session.apply_input_frame(&[query("alpha")], REVISION, Some(&fixture.snapshot))?;
    let outcome = session.apply_history_event(
        &selected(rows[0].target.clone()),
        &actions,
        REVISION,
        Some(&fixture.snapshot),
    )?;
    assert_eq!(
        outcome,
        WorkspaceMarkdownHistoryOutcome::Selected(WorkspaceMarkdownSearchOutcome::InvalidQuery)
    );
    assert_eq!(session.query(), "[");
    assert!(session.options().regex);
    assert!(session.search().validation().is_some());
    assert!(session.search().report().hits.is_empty());
    assert_eq!(session.search().history(), &["[", "alpha"]);
    Ok(())
}
