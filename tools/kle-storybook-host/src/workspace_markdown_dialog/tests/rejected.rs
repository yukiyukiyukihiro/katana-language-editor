use super::fixture::{Fixture, REVISION, event, mode, query};
use super::{Session, TestResult};
use crate::WorkspaceMarkdownSearchOutcome as Outcome;
use katana_ui_core::egui::text_command_surface::{
    KucDialogTarget, SelectionDialogEvent, SelectionDialogOperation,
};

#[derive(Debug, PartialEq, Eq)]
struct StateSnapshot {
    query: String,
    case_sensitive: bool,
    whole_word: bool,
    regex: bool,
    history: Vec<String>,
    validation: Option<String>,
    hits: Vec<HitSnapshot>,
    unreadable: Vec<std::path::PathBuf>,
}

fn snapshot(session: &Session) -> StateSnapshot {
    StateSnapshot {
        query: session.query().to_owned(),
        case_sensitive: session.options().case_sensitive,
        whole_word: session.options().whole_word,
        regex: session.options().regex,
        history: session.search().history().to_vec(),
        validation: session.search().validation().map(ToString::to_string),
        hits: hit_snapshot(session),
        unreadable: session
            .search()
            .report()
            .unreadable
            .iter()
            .map(|entry| entry.path.clone())
            .collect(),
    }
}

type HitSnapshot = (std::path::PathBuf, usize, std::ops::Range<usize>, String);

fn hit_snapshot(session: &Session) -> Vec<HitSnapshot> {
    session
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
        .collect()
}

fn seeded_session(fixture: &Fixture) -> TestResult<Session> {
    let mut session = Session::default();
    assert_eq!(
        session.apply_input_frame(&[query("seed")], REVISION, Some(&fixture.snapshot))?,
        Outcome::Recomputed
    );
    Ok(session)
}

#[test]
fn late_unknown_mode_rejects_entire_frame_without_any_state_change() -> TestResult {
    let fixture = Fixture::new("seed target")?;
    let mut session = seeded_session(&fixture)?;
    let before = snapshot(&session);
    let invalid = event(SelectionDialogOperation::ModeChanged {
        mode: KucDialogTarget::from_opaque_bytes(b"other"),
    });
    assert!(matches!(
        session.apply_input_frame(
            &[query("target"), invalid],
            REVISION,
            Some(&fixture.snapshot)
        ),
        Err(super::Error::UnknownMode)
    ));
    assert_eq!(snapshot(&session), before);
    Ok(())
}

#[test]
fn stale_and_future_revision_reject_without_mutating_seeded_state() -> TestResult {
    let fixture = Fixture::new("seed target")?;
    for received in [REVISION - 1, REVISION + 1] {
        let mut session = seeded_session(&fixture)?;
        let before = snapshot(&session);
        let invalid = SelectionDialogEvent {
            revision: received,
            ..query("target")
        };
        assert!(matches!(
            session.apply_input_frame(&[invalid], REVISION, Some(&fixture.snapshot)),
            Err(super::Error::StaleRevision { expected, received: actual })
                if expected == REVISION && actual == received
        ));
        assert_eq!(snapshot(&session), before);
    }
    Ok(())
}

#[test]
fn unknown_option_rejects_frame_without_partial_query_option_or_history_change() -> TestResult {
    let fixture = Fixture::new("seed target")?;
    let mut session = seeded_session(&fixture)?;
    let before = snapshot(&session);
    let invalid = event(SelectionDialogOperation::OptionChanged {
        mode: mode(),
        option: KucDialogTarget::from_opaque_bytes(b"unknown"),
        selected: true,
    });
    assert!(matches!(
        session.apply_input_frame(
            &[query("target"), invalid],
            REVISION,
            Some(&fixture.snapshot)
        ),
        Err(super::Error::UnknownOption)
    ));
    assert_eq!(snapshot(&session), before);
    Ok(())
}

#[test]
fn unsupported_late_event_rejects_frame_without_partial_state_change() -> TestResult {
    let fixture = Fixture::new("seed target")?;
    let mut session = seeded_session(&fixture)?;
    let before = snapshot(&session);
    let invalid = event(SelectionDialogOperation::Closed);
    assert!(matches!(
        session.apply_input_frame(
            &[query("target"), invalid],
            REVISION,
            Some(&fixture.snapshot)
        ),
        Err(super::Error::UnsupportedOperation)
    ));
    assert_eq!(snapshot(&session), before);
    Ok(())
}
