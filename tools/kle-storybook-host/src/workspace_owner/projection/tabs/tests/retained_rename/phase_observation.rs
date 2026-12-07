#![cfg(test)]

use super::{Scenario, TestResult, is_group_editor, normal_frame};
use std::rc::Rc;

pub(super) fn enabled_start(scenario: &mut Scenario) -> TestResult {
    let before = scenario.owner.borrow().projection.retained_tabs.clone();
    /* WHY: KUCは初回から操作ツリーを公開し、表示が確定するまで開始通知だけを保留する。 */
    let first = normal_frame(scenario)?;
    assert_single_pass(&first);
    assert_phase(&first, false, true)?;
    assert_pending(scenario, Some("g"));
    assert_same_session(scenario, &before);
    let enabled = normal_frame(scenario)?;
    assert_single_pass(&enabled);
    assert_phase(&enabled, false, true)?;
    assert_pending(scenario, Some("g"));
    assert_same_session(scenario, &before);
    Ok(())
}

pub(super) fn normal_start(scenario: &mut Scenario) -> TestResult<egui::FullOutput> {
    let before = scenario.owner.borrow().projection.retained_tabs.clone();
    enabled_start(scenario)?;
    let delivery = normal_frame(scenario)?;
    assert_phase(&delivery, false, true)?;
    assert_pending(scenario, None);
    assert_same_session(scenario, &before);
    Ok(delivery)
}

fn assert_same_session(
    scenario: &Scenario,
    before: &Option<Rc<crate::workspace_owner::projection::tabs::retained::RetainedTabSession>>,
) {
    let after = scenario.owner.borrow().projection.retained_tabs.clone();
    assert!(
        before
            .as_ref()
            .zip(after.as_ref())
            .is_some_and(|(a, b)| Rc::ptr_eq(a, b))
    );
}

fn assert_pending(scenario: &Scenario, expected: Option<&str>) {
    assert_eq!(
        scenario.owner.borrow().pending_inline_rename_group(),
        expected
    );
}

fn assert_single_pass(output: &egui::FullOutput) {
    assert_eq!(output.platform_output.num_completed_passes, 1);
    assert!(output.platform_output.request_discard_reasons.is_empty());
}

fn assert_phase(output: &egui::FullOutput, disabled: bool, focused: bool) -> TestResult {
    let observation = observe(output);
    let tree = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or_else(|| observation.clone())?;
    let editors = tree
        .nodes
        .iter()
        .filter(|(_, node)| is_group_editor(node))
        .collect::<Vec<_>>();
    assert!(
        matches!(editors.as_slice(), [(id, node)] if node.value() == Some("Group") && node.is_disabled() == disabled && (*id == tree.focus) == focused),
        "{observation}"
    );
    Ok(())
}

fn observe(output: &egui::FullOutput) -> String {
    let platform = &output.platform_output;
    let ax = platform.accesskit_update.as_ref().map(|tree| {
        let editors = tree
            .nodes
            .iter()
            .filter(|(_, node)| is_group_editor(node))
            .map(|(id, node)| (id, node.value(), node.is_disabled()))
            .collect::<Vec<_>>();
        format!("editors={editors:?}, tree_focus={:?}", tree.focus)
    });
    format!(
        "passes={}, discard={:?}, ax={ax:?}",
        platform.num_completed_passes, platform.request_discard_reasons
    )
}
