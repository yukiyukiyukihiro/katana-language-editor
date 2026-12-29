#![cfg(test)]

use super::super::super::{Case, fixture};
use super::{Scenario, TestResult, assert_editor, drive, project_candidate};

fn request_case(name: &str, requested: Option<&str>) -> TestResult<Case> {
    fixture::case_with_setup(Some(0), false, |owner| {
        let mut groups = owner.context.groups.groups().to_vec();
        groups[0].name = name.into();
        owner.context.groups = crate::TextTabGroups::new(groups);
        owner.pending_inline_rename_group = requested.map(str::to_owned);
        Ok(())
    })
}

fn candidate_frame(scenario: &mut Scenario) -> TestResult<egui::FullOutput> {
    drive(&scenario.context, &mut scenario.root, Vec::new())
}

fn assert_phase(
    output: &egui::FullOutput,
    name: &str,
    disabled: bool,
    focused: bool,
) -> TestResult {
    let tree = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing candidate AX tree")?;
    let editors = tree
        .nodes
        .iter()
        .filter(|(_, node)| is_editor(node))
        .collect::<Vec<_>>();
    assert!(
        matches!(editors.as_slice(), [(id, node)]
        if node.value() == Some(name) && node.is_disabled() == disabled && (*id == tree.focus) == focused),
        "expected disabled={disabled}, focused={focused}; editors={editors:?}, focus={:?}",
        tree.focus
    );
    Ok(())
}

fn assert_absent(output: &egui::FullOutput) -> TestResult {
    let tree = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing candidate AX tree")?;
    assert!(!tree.nodes.iter().any(|(_, node)| is_editor(node)));
    Ok(())
}

fn is_editor(node: &egui::accesskit::Node) -> bool {
    node.role() == egui::accesskit::Role::TextInput && node.label() == Some("Group name")
}

pub(super) fn enabled_candidate(scenario: &mut Scenario, name: &str) -> TestResult {
    let initial = candidate_frame(scenario)?;
    assert_phase(&initial, name, false, true)?;
    assert_eq!(
        scenario.owner.borrow().pending_inline_rename_group(),
        Some("g")
    );
    let enabled = candidate_frame(scenario)?;
    assert_eq!(
        scenario.owner.borrow().pending_inline_rename_group(),
        Some("g")
    );
    assert_phase(&enabled, name, false, true)
}

pub(super) fn delivered_candidate(scenario: &mut Scenario, name: &str) -> TestResult {
    let delivery = candidate_frame(scenario)?;
    assert_editor(&delivery, name, true)
}

#[test]
fn inline_request_requires_matching_live_non_demo_group_and_explicit_capability() -> TestResult {
    for (name, requested, offered, expected) in [
        ("Group", Some("g"), true, true),
        ("日本語⭐️", Some("g"), true, true),
        ("Group", Some("g"), false, false),
        ("Group", None, true, false),
        ("Group", Some("missing"), true, false),
        ("demo", Some("g"), true, false),
    ] {
        check_capability_case(name, requested, offered, expected)?;
    }
    Ok(())
}

fn check_capability_case(
    name: &str,
    requested: Option<&str>,
    offered: bool,
    expected: bool,
) -> TestResult {
    let mut scenario = Scenario::from_case(request_case(name, requested)?)?;
    let before = scenario
        .owner
        .borrow()
        .pending_inline_rename_group()
        .map(str::to_owned);
    project_candidate(&mut scenario, Some(offered))?;
    if expected {
        enabled_candidate(&mut scenario, name)?;
        delivered_candidate(&mut scenario, name)?;
    } else {
        for _ in 0..3 {
            assert_absent(&candidate_frame(&mut scenario)?)?;
        }
    }
    assert_eq!(
        scenario.owner.borrow().pending_inline_rename_group(),
        if expected { None } else { before.as_deref() }
    );
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    assert!(scenario.log.drain().is_empty());
    Ok(())
}

#[test]
fn started_receipt_rejects_borrow_conflict_without_clearing_request() -> TestResult {
    let mut scenario = Scenario::from_case(request_case("Group", Some("g"))?)?;
    project_candidate(&mut scenario, Some(true))?;
    enabled_candidate(&mut scenario, "Group")?;
    let borrowed = scenario.owner.borrow_mut();
    assert!(drive(&scenario.context, &mut scenario.root, Vec::new()).is_err());
    assert_eq!(borrowed.pending_inline_rename_group(), Some("g"));
    Ok(())
}

#[test]
fn started_receipt_rejects_stale_revision_or_replaced_request() -> TestResult {
    for stale_revision in [true, false] {
        let mut scenario = Scenario::from_case(request_case("Group", Some("g"))?)?;
        project_candidate(&mut scenario, Some(true))?;
        enabled_candidate(&mut scenario, "Group")?;
        {
            let mut owner = scenario.owner.borrow_mut();
            if stale_revision {
                owner.projection.revision += 1;
            } else {
                owner.pending_inline_rename_group = Some("other".into());
            }
        }
        assert!(candidate_frame(&mut scenario).is_err());
        assert_eq!(
            scenario.owner.borrow().pending_inline_rename_group(),
            Some(if stale_revision { "g" } else { "other" })
        );
    }
    Ok(())
}

#[test]
fn started_receipt_rejects_removed_live_group() -> TestResult {
    let mut scenario = Scenario::from_case(request_case("Group", Some("g"))?)?;
    project_candidate(&mut scenario, Some(true))?;
    enabled_candidate(&mut scenario, "Group")?;
    scenario.owner.borrow_mut().context.groups = crate::TextTabGroups::new(Vec::new());
    assert!(candidate_frame(&mut scenario).is_err());
    assert_eq!(
        scenario.owner.borrow().pending_inline_rename_group(),
        Some("g")
    );
    Ok(())
}
