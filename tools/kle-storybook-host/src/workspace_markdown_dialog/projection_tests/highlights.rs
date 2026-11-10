use super::super::WorkspaceMarkdownDialogSession;
use super::support::{Fixture, Support, TestResult};
use crate::search_dialog_option::SearchDialogOption;
use crate::workspace_markdown_dialog::tests::fixture::option;

const VS16_START: usize = 3;
const VS16_END: usize = 6;
const COMBINING_MARK_START: usize = 7;
const COMBINING_MARK_END: usize = 13;
const EMOJI_START: usize = 14;
const EMOJI_END: usize = 25;
const SEARCH_RESULT_COUNT: usize = 1;

#[test]
fn projects_grapheme_complete_highlights_without_changing_logical_ranges() -> TestResult {
    let fixture = Fixture::new("⭐️ が 👩‍💻")?;
    let mut session = WorkspaceMarkdownDialogSession::default();
    session.apply_input_frame(
        &[Support::query("️")],
        Support::REVISION,
        Some(&fixture.snapshot),
    )?;
    assert_vs16_projection(&mut session, &fixture)?;
    assert_other_graphemes(&mut session, &fixture)?;
    assert_repeat_query_and_zero_width(&mut session, &fixture)?;
    Ok(())
}

fn assert_vs16_projection(
    session: &mut WorkspaceMarkdownDialogSession,
    fixture: &Fixture,
) -> TestResult {
    assert_eq!(
        session.search().report().hits[0].byte_range,
        VS16_START..VS16_END
    );
    assert_eq!(
        &session.search().report().hits[0].snippet[VS16_START..VS16_END],
        "️"
    );
    let projection = Support::project(session, fixture)?;
    let row = &projection.mode.results[0];
    assert_eq!(row.snippet.as_deref(), Some("⭐️ が 👩‍💻"));
    assert_eq!(row.highlights, vec![(0, VS16_END)]);
    assert_eq!(
        projection.results.resolve_selection(
            &Support::selected(Support::REVISION, Support::row_mode(), row.target.clone()),
            Support::REVISION
        )?,
        (fixture.path.clone(), 0)
    );
    Ok(())
}

fn assert_other_graphemes(
    session: &mut WorkspaceMarkdownDialogSession,
    fixture: &Fixture,
) -> TestResult {
    for (needle, expected) in [
        ("゙", (COMBINING_MARK_START, COMBINING_MARK_END)),
        ("💻", (EMOJI_START, EMOJI_END)),
    ] {
        session.apply_input_frame(
            &[Support::query(needle)],
            Support::REVISION,
            Some(&fixture.snapshot),
        )?;
        let projection = session.project_mode(
            Support::REVISION,
            Support::labels(),
            Some(&fixture.snapshot),
        )?;
        assert_eq!(projection.mode.results[0].highlights, vec![expected]);
    }
    Ok(())
}

fn assert_repeat_query_and_zero_width(
    session: &mut WorkspaceMarkdownDialogSession,
    fixture: &Fixture,
) -> TestResult {
    session.apply_input_frame(
        &[Support::query("")],
        Support::REVISION,
        Some(&fixture.snapshot),
    )?;
    session.apply_input_frame(
        &[Support::query("⭐️")],
        Support::REVISION,
        Some(&fixture.snapshot),
    )?;
    let projection = Support::project(session, fixture)?;
    assert_eq!(projection.mode.results[0].highlights, vec![(0, VS16_END)]);
    assert_zero_width(session, fixture)
}

fn assert_zero_width(
    session: &mut WorkspaceMarkdownDialogSession,
    fixture: &Fixture,
) -> TestResult {
    session.apply_input_frame(
        &[
            option(SearchDialogOption::UseRegex, true),
            Support::query("^"),
        ],
        Support::REVISION,
        Some(&fixture.snapshot),
    )?;
    let projection = Support::project(session, fixture)?;
    assert_eq!(projection.mode.results.len(), SEARCH_RESULT_COUNT);
    assert!(projection.mode.results[0].highlights.is_empty());
    Ok(())
}
