#![cfg(test)]

use super::{Case, TabCatalog, TabStripProposalPortHandle, TestResult, WorkspaceTabPort, fixture};
use crate::{SaveOutcome, SaveSkip, SaveStage, WorkspaceSaveReport, WorkspaceTabOutcome};
use std::rc::Rc;

pub(super) fn offered_case(initial_name: &str, offered: bool) -> TestResult<Case> {
    let mut case = fixture::case_with_group(Some(0), false, "g", initial_name)?;
    case.owner.borrow_mut().pending_inline_rename_group = Some("g".into());
    let borrowed = case.owner.borrow();
    let mut catalog = TabCatalog::new(&borrowed)?;
    catalog.groups[0].rename_offered = offered;
    let stamp = borrowed.binding_stamp()?;
    let revision = borrowed.projection.revision;
    drop(borrowed);
    case.correlation = catalog.correlation.clone();
    case.handle = TabStripProposalPortHandle::new(WorkspaceTabPort {
        owner: Rc::downgrade(&case.owner),
        stamp,
        revision,
        catalog,
        outcomes: case.log.clone(),
    });
    Ok(case)
}

pub(super) fn assert_rename_records(records: &[WorkspaceTabOutcome], name: &str) -> TestResult {
    match records {
        [
            WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Rename {
                id,
                name: queued_name,
            }),
            WorkspaceTabOutcome::Group(crate::WorkspaceOperation {
                outcome: Ok(report),
                binding_epoch: Ok(0),
            }),
        ] if id == "g" && queued_name == name => {
            assert_unregistered_save_report(report);
            Ok(())
        }
        _ => Err(format!("rename {name:?} produced unexpected records: {records:#?}").into()),
    }
}

fn assert_unregistered_save_report(report: &WorkspaceSaveReport) {
    let expected = [
        (SaveStage::SettingsSerialize, true),
        (SaveStage::SettingsPrepareDir, true),
        (SaveStage::SettingsWrite, true),
        (SaveStage::WorkspaceDecision, true),
        (SaveStage::GlobalDecision, false),
        (SaveStage::V2Serialize, true),
        (SaveStage::V2PrepareDir, true),
        (SaveStage::V2Write, true),
    ];
    assert_eq!(report.attempts.len(), expected.len());
    for (attempt, (stage, succeeded)) in report.attempts.iter().zip(expected) {
        assert_eq!(attempt.stage, stage);
        assert_save_outcome(&attempt.outcome, succeeded);
    }
}

fn assert_save_outcome(outcome: &SaveOutcome, succeeded: bool) {
    if succeeded {
        assert!(matches!(outcome, SaveOutcome::Succeeded), "{outcome:?}");
    } else {
        assert!(
            matches!(
                outcome,
                SaveOutcome::Skipped(SaveSkip::UnregisteredWorkspace)
            ),
            "{outcome:?}"
        );
    }
}
