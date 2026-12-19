#![cfg(test)]

use super::{
    Fixture, FunctionalRunState, TestResult, assert_media, checked_saved_session_bytes, effect,
    evidence, tab_close_input, tab_receipts,
};
use crate::functional_input::ObservedFrame;
use kle_storybook_host::WorkspaceBulkClose;

mod artifacts;
mod state;

const INPUT: &str = "input";
const APPLIED: &str = "applied";
const SETTLED: &str = "settled";

const CASES: [Case; 4] = [
    Case {
        id: "close-others",
        env: "KLE_BULK_CLOSE_OTHERS_EVIDENCE_DIR",
        label: "Close Others",
        action: WorkspaceBulkClose::Others(1),
        anchor: "second.md",
        before_active: Some("second.md"),
        active: Some("second.md"),
        remaining: &["second.md"],
    },
    Case {
        id: "close-all",
        env: "KLE_BULK_CLOSE_ALL_EVIDENCE_DIR",
        label: "Close All",
        action: WorkspaceBulkClose::All,
        anchor: "second.md",
        before_active: Some("second.md"),
        active: None,
        remaining: &[],
    },
    Case {
        id: "close-right",
        env: "KLE_BULK_CLOSE_RIGHT_EVIDENCE_DIR",
        label: "Close Tabs to Right",
        action: WorkspaceBulkClose::Right(1),
        anchor: "second.md",
        before_active: Some("second.md"),
        active: Some("second.md"),
        remaining: &["document.md", "second.md"],
    },
    Case {
        id: "close-left",
        env: "KLE_BULK_CLOSE_LEFT_EVIDENCE_DIR",
        label: "Close Tabs to Left",
        action: WorkspaceBulkClose::Left(2),
        anchor: "third.md",
        before_active: Some("third.md"),
        active: Some("third.md"),
        remaining: &["third.md", "fourth.md"],
    },
];

struct Case {
    id: &'static str,
    env: &'static str,
    label: &'static str,
    action: WorkspaceBulkClose,
    anchor: &'static str,
    before_active: Option<&'static str>,
    active: Option<&'static str>,
    remaining: &'static [&'static str],
}

#[test]
fn storybook_actual_kuc_bulk_close_emits_four_independent_three_stage_media_cases() -> TestResult {
    for case in &CASES {
        run_case(case).map_err(|error| format!("{}: {error}", case.id))?;
    }
    Ok(())
}

fn run_case(case: &Case) -> TestResult {
    let mut fixture = state::setup(case)?;
    let original_bytes = checked_saved_session_bytes(&fixture)?;
    let before = tab_receipts(&fixture.host);
    let output = evidence::Output::new_with(case.env)?;
    let queued = tab_close_input::choose(&mut fixture, case.anchor, case.label)?;
    assert_eq!(checked_saved_session_bytes(&fixture)?, original_bytes);
    state::queued(&fixture, case)?;
    let queued = capture(&fixture, &output, queued, INPUT)?;
    let (applied, settled, applied_bytes) = settle(&mut fixture, &output, case)?;
    let facts = effect::bulk_close_facts(
        &fixture.host,
        before,
        case.action,
        (&queued, &applied, &settled),
    )?;
    evidence::assert_sequence(output.path(), &[INPUT, APPLIED, SETTLED])?;
    output.write_snapshots(&original_bytes, &applied_bytes)?;
    artifacts::write(output.path(), case, facts, (queued, applied, settled))
}

fn settle(
    fixture: &mut Fixture,
    output: &evidence::Output,
    case: &Case,
) -> TestResult<(effect::FrameStamp, effect::FrameStamp, Vec<u8>)> {
    let applied = idle(fixture)?;
    state::applied(fixture, case)?;
    let applied = capture(fixture, output, applied, APPLIED)?;
    let saved = checked_saved_session_bytes(fixture)?;
    let settled = idle(fixture)?;
    state::applied(fixture, case)?;
    assert_eq!(checked_saved_session_bytes(fixture)?, saved);
    state::source_files(fixture)?;
    let settled = capture(fixture, output, settled, SETTLED)?;
    Ok((applied, settled, saved))
}

fn idle(fixture: &mut Fixture) -> TestResult<ObservedFrame<()>> {
    Ok(fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?)
}

fn capture(
    fixture: &Fixture,
    output: &evidence::Output,
    frame: ObservedFrame<()>,
    stage: &str,
) -> TestResult<effect::FrameStamp> {
    let stamp = effect::FrameStamp::capture(&frame)?;
    let receipt = frame.write_artifact(&fixture.host, output.path(), stage)?;
    assert_eq!(receipt.stage_id(), stage);
    assert_media(output.path(), stage)?;
    Ok(stamp)
}
