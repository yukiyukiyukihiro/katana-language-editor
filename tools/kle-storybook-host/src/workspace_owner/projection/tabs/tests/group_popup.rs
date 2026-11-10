#![cfg(test)]

use super::super::fixture;
use super::create_menu::has_button;
use super::{Scenario, TestResult, click, drive, unique_center};
use katana_language_editor::HostProjectionProvider;

#[path = "group_popup/actions.rs"]
mod actions;
#[path = "group_popup/external_attribute.rs"]
mod external_attribute;
#[path = "group_popup/normal_close.rs"]
mod normal_close;
#[path = "group_popup/queued_authorization.rs"]
mod queued_authorization;
use actions::Operation;

const CONTROLS: &[&str] = &[
    "Ungroup",
    "Close Group",
    "#4A90D9",
    "#D94A4A",
    "#4AD97A",
    "#D9A04A",
    "#9B59B6",
    "#F1C40F",
    "#1ABC9C",
];

impl Scenario {
    fn open_header(&mut self, name: &str) -> TestResult<egui::FullOutput> {
        let output = drive(&self.context, &mut self.root, Vec::new())?;
        let header = unique_center(&output, name, egui::accesskit::Role::Button)?;
        click(
            &self.context,
            &mut self.root,
            header,
            egui::PointerButton::Secondary,
        )
    }

    pub(super) fn refresh(&mut self) -> TestResult<egui::FullOutput> {
        let lease = self
            .provider
            .synchronize_lease()
            .map_err(|error| format!("refresh: {error:?}"))?;
        self.root
            .synchronize_with_lease(lease)
            .map_err(|error| error.to_string())?;
        drive(&self.context, &mut self.root, Vec::new())
    }

    fn rename_open_group_to_demo(&mut self) -> TestResult<egui::FullOutput> {
        let menu = self.open_header("Group")?;
        assert_controls(&menu, true)?;
        let operation =
            self.owner
                .borrow_mut()
                .apply_group_lifecycle(crate::GroupLifecycleAction::Rename {
                    id: "g".into(),
                    name: "demo".into(),
                })?;
        operation.binding_epoch?;
        assert!(!operation.outcome?.has_failed());
        self.refresh()
    }
}

fn assert_controls(output: &egui::FullOutput, offered: bool) -> TestResult {
    for name in CONTROLS {
        assert_eq!(has_button(output, name)?, offered, "popup control: {name}");
    }
    Ok(())
}

#[test]
fn new_popup_opening_depends_on_name_not_group_id() -> TestResult {
    for (id, name, offered) in [
        ("g", "demo", false),
        ("demo", "demo", false),
        ("demo", "Ordinary", true),
    ] {
        let case = fixture::case_with_group(Some(0), false, id, name)?;
        let mut scenario = Scenario::from_case(case)?;
        let before = scenario.owner.borrow().view().groups.groups().to_vec();
        let menu = scenario.open_header(name)?;
        assert_controls(&menu, offered)?;
        assert_eq!(scenario.owner.borrow().view().groups.groups(), before);
        assert!(scenario.log.drain().is_empty());
        assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    }
    Ok(())
}

#[test]
fn open_popup_keeps_its_actions_after_demo_rename_and_reprojection() -> TestResult {
    for (operation, control_text) in [
        (Operation::Recolor, "#D94A4A"),
        (Operation::Ungroup, "Ungroup"),
        (Operation::Close, "Close Group"),
    ] {
        let mut scenario = Scenario::new()?;
        let menu = scenario.rename_open_group_to_demo()?;
        assert_controls(&menu, true)?;
        let before = scenario.owner.borrow().view().groups.groups().to_vec();
        let point = unique_center(&menu, control_text, egui::accesskit::Role::Button)?;
        click(
            &scenario.context,
            &mut scenario.root,
            point,
            egui::PointerButton::Primary,
        )?;
        assert_eq!(scenario.owner.borrow().view().groups.groups(), before);
        assert!(scenario.provider.advance_workspace_update()?);
        actions::assert_applied(&mut scenario, operation)?;
    }
    Ok(())
}

#[test]
fn closed_popup_cannot_reopen_when_its_group_has_become_demo() -> TestResult {
    let mut scenario = Scenario::new()?;
    let menu = scenario.rename_open_group_to_demo()?;
    assert_controls(&menu, true)?;
    let tab = unique_center(&menu, "a.md", egui::accesskit::Role::Label)?;
    let closed = click(
        &scenario.context,
        &mut scenario.root,
        tab,
        egui::PointerButton::Primary,
    )?;
    assert_controls(&closed, false)?;
    let after = scenario.open_header("demo")?;
    assert_controls(&after, false)?;
    assert!(scenario.log.drain().is_empty());
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    Ok(())
}
