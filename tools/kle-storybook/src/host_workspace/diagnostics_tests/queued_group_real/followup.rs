#![cfg(test)]

use super::{Scenario, TestResult};
use crate::host_types_runtime::host_workspace::diagnostics::{
    DiagnosticRecord, Disposition, WorkspaceDiagnosticConsumer,
};
use kle_storybook_host::{GroupLifecycleAction, WorkspaceReportSeverity};

pub(super) fn verify(
    scenario: &Scenario,
    consumer: &mut WorkspaceDiagnosticConsumer,
) -> TestResult {
    let before = consumer.delivered_count();
    scenario
        .workspace
        .owner
        .borrow_mut()
        .queue_group_popup_action(GroupLifecycleAction::Ungroup {
            id: scenario.group.clone(),
        })?;
    let (records, result) = scenario.workspace.advance_ui_pass(&scenario.context);
    result?;
    assert_applied_receipt(&records)?;
    consumer.complete(records, Ok(()))?;
    assert_eq!(consumer.delivered_count(), before + 1);
    let last = consumer.delivered();
    assert_eq!(
        last.last().ok_or("missing applied receipt")?.disposition,
        Disposition::Observed
    );
    assert!(scenario.groups().is_empty());
    verify_no_replay(scenario, consumer, before + 1)
}

fn verify_no_replay(
    scenario: &Scenario,
    consumer: &mut WorkspaceDiagnosticConsumer,
    delivered: usize,
) -> TestResult {
    let (again, result) = scenario.workspace.advance_ui_pass(&scenario.context);
    result?;
    assert!(again.is_empty());
    consumer.complete(again, Ok(()))?;
    assert_eq!(consumer.delivered_count(), delivered);
    assert!(scenario.groups().is_empty());
    assert!(scenario.workspace.effect_records(0).is_empty());
    Ok(())
}

fn assert_applied_receipt(records: &[DiagnosticRecord]) -> TestResult {
    let [DiagnosticRecord::TabEffect { receipt, .. }] = records else {
        return Err("expected one tab operation receipt".into());
    };
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::Observed);
    Ok(())
}
