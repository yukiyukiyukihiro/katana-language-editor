#![cfg(test)]

use super::{Action, Scenario, TestResult, input, snapshot};
use crate::workspace_owner::projection::tabs::tests::root_membership::{click, drive};
use crate::{WorkspaceTabOutcome, WorkspaceTabRejection};
use egui::accesskit::Role;

#[test]
fn stale_popup_rejection_preserves_the_current_root_menu_session() -> TestResult {
    for action in [
        Action::Rename {
            id: "g".into(),
            name: "Renamed".into(),
        },
        Action::Recolor {
            id: "g".into(),
            color_hex: "#D94A4A".into(),
        },
        Action::Ungroup { id: "g".into() },
        Action::Close { id: "g".into() },
    ] {
        verify_current_menu(action)?;
    }
    Ok(())
}

fn verify_current_menu(action: Action) -> TestResult {
    let mut scenario = Scenario::new()?;
    setup(&mut scenario, &action)?;
    apply_external_recolor_and_dismiss(&mut scenario)?;
    open_current_menu(&mut scenario)?;
    assert_stale_rejection(&mut scenario)?;
    assert_followup_ungroup(&mut scenario)
}

fn setup(scenario: &mut Scenario, stale: &Action) -> TestResult {
    input::enqueue(scenario, stale)?;
    assert_eq!(
        scenario.owner.borrow().pending_group_popup_action(),
        Some(stale)
    );
    assert!(matches!(
        scenario.log.drain().as_slice(),
        [WorkspaceTabOutcome::GroupQueued(actual)] if actual == stale
    ));
    Ok(())
}

fn apply_external_recolor_and_dismiss(scenario: &mut Scenario) -> TestResult {
    let operation = scenario
        .owner
        .borrow_mut()
        .apply_group_lifecycle(Action::Recolor {
            id: "g".into(),
            color_hex: "#4AD97A".into(),
        })?;
    operation.binding_epoch?;
    assert!(!operation.outcome?.has_failed());
    assert!(scenario.log.drain().is_empty());
    scenario.refresh()?;
    // 属性更新はpopupを保持するため、新規menuの準備は実Escapeで閉じる。
    let refreshed = dismiss_current_popup(scenario)?;
    let tree = refreshed
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AX tree after external Recolor")?;
    assert!(!tree.nodes.iter().any(|(_, node)| is_ungroup_button(node)));
    assert!(scenario.log.drain().is_empty());
    Ok(())
}

fn dismiss_current_popup(scenario: &mut Scenario) -> TestResult<egui::FullOutput> {
    let events = [true, false]
        .map(|pressed| egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        })
        .to_vec();
    drive(&scenario.context, &mut scenario.root, events)
}

fn is_ungroup_button(node: &egui::accesskit::Node) -> bool {
    node.role() == Role::Button && node.label() == Some("Ungroup")
}

fn open_current_menu(scenario: &mut Scenario) -> TestResult {
    let menu = scenario.open_header("Group")?;
    input::ready_center(scenario, menu, "Ungroup", Role::Button)?;
    Ok(())
}

fn assert_stale_rejection(scenario: &mut Scenario) -> TestResult {
    let baseline = snapshot::capture(scenario)?;
    assert!(scenario.provider.advance_workspace_update()?);
    assert!(matches!(
        scenario.log.drain().as_slice(),
        [WorkspaceTabOutcome::Rejected(
            WorkspaceTabRejection::QueuedGroupProjectionChanged
        )]
    ));
    assert!(
        scenario
            .owner
            .borrow()
            .pending_group_popup_action()
            .is_none()
    );
    assert_eq!(snapshot::capture(scenario)?, baseline);
    Ok(())
}

fn assert_followup_ungroup(scenario: &mut Scenario) -> TestResult {
    let output = scenario.refresh()?;
    let ungroup = input::ready_center(scenario, output, "Ungroup", Role::Button)?;
    let before_documents = scenario.owner.borrow().view().documents.clone();
    click(
        &scenario.context,
        &mut scenario.root,
        ungroup,
        egui::PointerButton::Primary,
    )?;
    assert!(matches!(
        scenario.log.drain().as_slice(),
        [WorkspaceTabOutcome::GroupQueued(Action::Ungroup { id })] if id == "g"
    ));
    assert!(scenario.provider.advance_workspace_update()?);
    assert_ungroup_applied(scenario, &before_documents)
}

fn assert_ungroup_applied(
    scenario: &mut Scenario,
    before_documents: &[crate::WorkspaceDocumentView],
) -> TestResult {
    let outcomes = scenario.log.drain();
    let [WorkspaceTabOutcome::Group(applied)] = outcomes.as_slice() else {
        return Err(format!("expected applied Ungroup operation: {outcomes:?}").into());
    };
    applied.binding_epoch?;
    assert!(
        !applied
            .outcome
            .as_ref()
            .map_err(|error| error.to_string())?
            .has_failed()
    );
    let owner = scenario.owner.borrow();
    let after = owner.view();
    assert!(after.groups.groups().is_empty());
    assert_eq!(after.documents, before_documents);
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    Ok(())
}
