use super::{
    TestResult, case_support,
    close_cases::{Action, CASES, Case, Outcome},
    expected::ExpectedRegistry,
    fixture::{C_SLOT, D_SLOT, Fixture},
    queued_session, save_expectations,
    snapshot::OwnerSnapshot,
};
use crate::{
    ActiveDocumentView, DocumentAdmissionError, WorkspaceCloseOutcome, WorkspaceCloseReport,
    WorkspaceOwnerUnavailable, WorkspaceSaveReport,
};
use serde_json::Value;
use std::fs;

mod expectation;
mod io_failure;

struct Observed {
    close: Option<WorkspaceCloseOutcome>,
    pinned: Option<Option<bool>>,
    save: Option<WorkspaceSaveReport>,
    unavailable: Vec<WorkspaceOwnerUnavailable>,
    epoch: u64,
}

#[test]
fn close_pin_literal_matrix_preserves_branch_specific_state_and_real_saves() -> TestResult {
    for case in CASES {
        run_case(case)?;
    }
    Ok(())
}

fn run_case(case: &Case) -> TestResult {
    let mut f = case_support::prepared(case.policy)?;
    assert_before(&f, case)?;
    let expanded = queued_session::expected_expanded(f.directory.path());
    queued_session::assert_expanded(&f, &expanded)?;
    let expected_files = expected_files(&f, case, &expanded);
    let before = OwnerSnapshot::capture(&f)?;
    f.expected = expectation::registry(case);
    let observed = execute(&mut f, case.action)?;
    check_outcome(&f, case, &observed);
    check_state(&f, case, observed.epoch)?;
    match &observed.save {
        Some(report) => {
            assert!(case.save, "{}", case.name);
            save_expectations::report(report, true, None);
            queued_session::files(&f, &expected_files.0, &expected_files.1, &expected_files.2)?;
        }
        None => {
            assert!(!case.save, "{}", case.name);
            if matches!(case.outcome, Outcome::Pending) {
                let request = before.assert_fresh_pending_close_request(&mut f)?;
                before.unchanged_with_pending_close(&f, Some(request))?;
            } else {
                before.unchanged(&f)?;
            }
        }
    }
    f.unchanged_hosts()
}

fn assert_before(f: &Fixture, case: &Case) -> TestResult {
    let settings_before = save_expectations::settings(
        f,
        &[],
        Some(super::close_cases::INVALID_INDEX),
        case_support::behavior(case.policy),
    );
    assert_eq!(f.saved()?, settings_before, "{}", case.name);
    assert_eq!(
        f.owner.view().settings.global(),
        save_expectations::global(f, false)
    );
    Ok(())
}

fn execute(f: &mut Fixture, action: Action) -> TestResult<Observed> {
    if let Action::Pin(index) = action {
        return execute_pin(f, index);
    }
    let op = match action {
        Action::Normal(i) => f.owner.request_close_document(i)?,
        Action::Force(i) => f.owner.force_close_document(i)?,
        Action::Bulk(action) => f.owner.close_documents_bulk(action)?,
        Action::Pin(_) => unreachable!(),
    };
    let WorkspaceCloseReport {
        outcome,
        persistence,
        unavailable,
        reselected_active: _,
    } = op.outcome;
    let save: Result<Option<WorkspaceSaveReport>, DocumentAdmissionError> = persistence.transpose();
    Ok(Observed {
        close: Some(outcome),
        pinned: None,
        save: save?,
        unavailable,
        epoch: op.binding_epoch?,
    })
}

fn execute_pin(f: &mut Fixture, index: usize) -> TestResult<Observed> {
    let op = f.owner.toggle_pin(index)?;
    Ok(Observed {
        close: None,
        pinned: Some(op.outcome.pinned),
        save: Some(op.outcome.persistence?),
        unavailable: Vec::new(),
        epoch: op.binding_epoch?,
    })
}

fn check_outcome(f: &Fixture, case: &Case, actual: &Observed) {
    let expected = match case.outcome {
        Outcome::Closed(path) => Some(WorkspaceCloseOutcome::Closed {
            path: path.map(|i| f.paths[i].clone()),
        }),
        Outcome::Pending => Some(WorkspaceCloseOutcome::PendingConfirmation { index: 1 }),
        Outcome::Pinned => Some(WorkspaceCloseOutcome::Pinned),
        Outcome::PolicyMissing => Some(WorkspaceCloseOutcome::Unavailable(
            WorkspaceOwnerUnavailable::ConfirmClosePolicy,
        )),
        Outcome::Bulk => Some(WorkspaceCloseOutcome::BulkProcessed),
        Outcome::InvalidOthers => Some(WorkspaceCloseOutcome::InvalidOthersIndex),
        Outcome::Pin(value) => {
            assert_eq!(actual.pinned, Some(value), "{}", case.name);
            None
        }
    };
    assert_eq!(actual.close, expected, "{}", case.name);
    assert_eq!(actual.unavailable, case.unavailable, "{}", case.name);
}

fn check_state(f: &Fixture, case: &Case, epoch: u64) -> TestResult {
    assert_eq!(epoch, case.epoch, "{}", case.name);
    assert_eq!(f.epoch()?, case.epoch, "{}", case.name);
    assert_eq!(f.owner.view().raw_active_index, case.raw, "{}", case.name);
    check_pending_indices(f, case);
    let groups = save_expectations::group(f, case.group_members);
    assert_eq!(
        serde_json::to_value(f.owner.view().groups.groups())?,
        groups,
        "{}",
        case.name
    );
    let path = case.active.map(|i| f.paths[i].clone());
    match f.owner.view().active {
        ActiveDocumentView::Text { path: p, .. } | ActiveDocumentView::Unloaded { path: p } => {
            assert_eq!(Some(p), path, "{}", case.name)
        }
        ActiveDocumentView::None => assert_eq!(path, None, "{}", case.name),
        ActiveDocumentView::InvalidRaw { .. } => return Err("unexpected invalid active".into()),
    }
    assert_eq!(fs::read(&f.paths[0])?, b"file 0\n");
    assert_eq!(fs::read(&f.paths[2])?, b"file 2\n");
    Ok(())
}

fn check_pending_indices(f: &Fixture, case: &Case) {
    let view = f.owner.view();
    assert_eq!(
        view.pending_close_raw_index, case.pending_close,
        "{}",
        case.name
    );
    assert_eq!(
        view.pending_close_confirm,
        expectation::current_pending(case),
        "{}",
        case.name
    );
}

fn expected_files(f: &Fixture, case: &Case, expanded: &[String]) -> (Value, Value, Value) {
    let tabs: Vec<_> = case.slots.iter().map(|s| s.0).collect();
    let pinned: Vec<_> = case.slots.iter().map(|s| (s.0, s.1)).collect();
    (
        save_expectations::settings(f, &tabs, case.raw, case_support::behavior(case.policy)),
        save_expectations::global(f, true),
        queued_session::session(
            f,
            &pinned,
            case.active,
            save_expectations::group(f, case.group_members),
            expanded,
        ),
    )
}

#[test]
fn actual_settings_write_io_failure_is_not_a_successful_save() -> TestResult {
    io_failure::settings_write()
}
