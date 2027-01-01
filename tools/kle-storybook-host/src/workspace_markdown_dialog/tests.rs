pub(super) mod fixture;
mod rejected;

use super::{WorkspaceMarkdownDialogError as Error, WorkspaceMarkdownDialogSession as Session};
use crate::WorkspaceMarkdownSearchOutcome as Outcome;
use crate::search_dialog_option::SearchDialogOption;
use fixture::{Fixture, option, query, submit};
use katana_ui_core::egui::text_command_surface::SelectionDialogEvent;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn searches_markdown_and_preserves_exact_unicode_byte_range() -> TestResult {
    let fixture = Fixture::new("前 日本語⭐️ 後\n")?;
    let mut session = Session::default();
    assert_eq!(
        session.apply_input_frame(&[query("日本語⭐️")], 7, Some(&fixture.snapshot))?,
        Outcome::Recomputed
    );
    assert_eq!(session.search().report().hits.len(), 1);
    let hit = &session.search().report().hits[0];
    assert_eq!(hit.path, fixture.path);
    assert_eq!(hit.line_index, 0);
    assert_eq!(hit.byte_range, 4..19);
    assert_eq!(&fixture.text[hit.byte_range.clone()], "日本語⭐️");
    assert_eq!(hit.snippet, "前 日本語⭐️ 後");
    assert_eq!(session.query(), "日本語⭐️");
    assert_eq!(session.search().history(), &["日本語⭐️"]);
    Ok(())
}

#[test]
fn flags_change_real_search_results_and_regex_mode() -> TestResult {
    let fixture = Fixture::new("a A ab")?;
    let mut session = Session::default();
    recompute(&mut session, &[query("a")], &fixture)?;
    assert_eq!(session.search().report().hits.len(), 3);
    recompute(
        &mut session,
        &[option(SearchDialogOption::MatchWord, true)],
        &fixture,
    )?;
    assert_eq!(session.search().report().hits.len(), 2);
    recompute(
        &mut session,
        &[option(SearchDialogOption::MatchCase, true)],
        &fixture,
    )?;
    assert_eq!(session.search().report().hits.len(), 1);
    assert_regex_mode(&mut session, &fixture)
}

fn assert_regex_mode(session: &mut Session, fixture: &Fixture) -> TestResult {
    recompute(
        session,
        &[option(SearchDialogOption::UseRegex, true), query("A|ab")],
        fixture,
    )?;
    assert_eq!(session.search().report().hits.len(), 2);
    assert_eq!(session.query(), "A|ab");
    assert!(
        session.options().case_sensitive && session.options().whole_word && session.options().regex
    );
    assert!(session.search().validation().is_none());
    Ok(())
}

fn recompute(
    session: &mut Session,
    events: &[SelectionDialogEvent],
    fixture: &Fixture,
) -> TestResult {
    assert_eq!(
        session.apply_input_frame(events, fixture::REVISION, Some(&fixture.snapshot))?,
        Outcome::Recomputed
    );
    Ok(())
}

#[test]
fn invalid_regex_is_remembered_with_validation() -> TestResult {
    let fixture = Fixture::new("Alpha alpha")?;
    let mut session = Session::default();
    assert_eq!(
        session.apply_input_frame(
            &[
                option(SearchDialogOption::MatchCase, true),
                option(SearchDialogOption::MatchWord, true),
                option(SearchDialogOption::UseRegex, true),
                query("["),
            ],
            7,
            Some(&fixture.snapshot),
        )?,
        Outcome::InvalidQuery
    );
    assert!(session.search().validation().is_some());
    assert_eq!(session.search().history(), &["[".to_owned()]);
    assert!(
        session.options().case_sensitive && session.options().whole_word && session.options().regex
    );
    Ok(())
}

#[test]
fn same_key_submit_keeps_disk_result_until_clear_recomputes() -> TestResult {
    let fixture = Fixture::new("needle")?;
    let mut session = Session::default();
    session.apply_input_frame(&[query("needle")], 7, Some(&fixture.snapshot))?;
    std::fs::write(&fixture.path, "changed")?;
    assert_eq!(
        session.apply_input_frame(&[submit()], 7, Some(&fixture.snapshot))?,
        Outcome::Unchanged
    );
    assert_eq!(session.search().report().hits.len(), 1);
    assert_cached_inputs(&session);
    session.clear_workspace_results();
    assert_eq!(
        session.apply_input_frame(&[], 7, Some(&fixture.snapshot))?,
        Outcome::Recomputed
    );
    assert!(session.search().report().hits.is_empty());
    assert_cached_inputs(&session);
    Ok(())
}

fn assert_cached_inputs(session: &Session) {
    assert_eq!(session.query(), "needle");
    assert_eq!(session.search().history(), &["needle"]);
    assert!(!session.options().case_sensitive);
    assert!(!session.options().whole_word);
    assert!(!session.options().regex);
}

#[test]
fn empty_passive_is_unchanged_but_empty_input_clears() -> TestResult {
    let fixture = Fixture::new("text")?;
    let mut session = Session::default();
    assert_eq!(
        session.apply_input_frame(&[], 7, Some(&fixture.snapshot))?,
        Outcome::Unchanged
    );
    assert_eq!(
        session.apply_input_frame(&[query("")], 7, Some(&fixture.snapshot))?,
        Outcome::Cleared
    );
    Ok(())
}
