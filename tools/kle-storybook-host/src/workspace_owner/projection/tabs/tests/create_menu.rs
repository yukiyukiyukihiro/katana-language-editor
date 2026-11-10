#![cfg(test)]

use super::super::{Case, fixture};
use super::{Scenario, TestResult, click, drive, unique_center};
use crate::WorkspaceLeaseProvider;
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootFactory;
use std::rc::Rc;

#[path = "create_menu/close_scope.rs"]
pub(super) mod close_scope;

#[path = "create_menu/creation.rs"]
mod creation;

impl Scenario {
    pub(super) fn from_case(case: Case) -> TestResult<Self> {
        let path = case.files[0].clone();
        let bytes = std::fs::read(&path)?;
        let mut provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
        let lease = provider
            .retain_lease()
            .map_err(|error| format!("lease: {error:?}"))?;
        let root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease)
            .map_err(|error| error.to_string())?;
        let context = egui::Context::default();
        context.enable_accesskit();
        Ok(Self {
            owner: case.owner,
            provider,
            root,
            log: case.log,
            context,
            path,
            bytes,
            _directory: case._directory,
        })
    }

    fn open_tab_menu(&mut self) -> TestResult<egui::FullOutput> {
        let initial = drive(&self.context, &mut self.root, Vec::new())?;
        let tab = unique_center(&initial, "a.md", egui::accesskit::Role::Label)?;
        click(
            &self.context,
            &mut self.root,
            tab,
            egui::PointerButton::Secondary,
        )
    }

    fn open_group_submenu(&mut self, menu: &egui::FullOutput) -> TestResult<egui::FullOutput> {
        let position = unique_center(menu, "Add to Group", egui::accesskit::Role::Button)?;
        click(
            &self.context,
            &mut self.root,
            position,
            egui::PointerButton::Primary,
        )
    }
}

pub(super) fn has_button(output: &egui::FullOutput, name: &str) -> TestResult<bool> {
    let tree: &egui::accesskit::TreeUpdate = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AX tree")?;
    Ok(has_button_in_tree(tree, name))
}

fn has_button_in_tree(tree: &egui::accesskit::TreeUpdate, name: &str) -> bool {
    tree.nodes
        .iter()
        .any(|(_, node)| node.role() == egui::accesskit::Role::Button && node.label() == Some(name))
}

#[test]
fn close_scopes_keep_fixed_english_labels_and_order() -> TestResult {
    let mut scenario = Scenario::new()?;
    let menu = scenario.open_tab_menu()?;
    let mut previous = close_scope::menu_close_center(&menu)?.y;
    for name in [
        "Close Others",
        "Close All",
        "Close Tabs to Right",
        "Close Tabs to Left",
    ] {
        let center = unique_center(&menu, name, egui::accesskit::Role::Button)?;
        assert!(previous < center.y);
        previous = center.y;
    }
    Ok(())
}

#[test]
fn ungrouped_without_non_demo_group_offers_create_flat() -> TestResult {
    for demo_only in [false, true] {
        let case = fixture::case_with_setup(Some(0), false, |owner| {
            let mut groups = owner.context.groups.groups().to_vec();
            if demo_only {
                groups[0].id = "demo".into();
                groups[0].members.clear();
            } else {
                groups.clear();
            }
            owner.context.groups = crate::TextTabGroups::new(groups);
            Ok(())
        })?;
        let mut scenario = Scenario::from_case(case)?;
        let menu = scenario.open_tab_menu()?;
        assert!(has_button(&menu, "Create New Group")?);
        assert!(!has_button(&menu, "Add to Group")?);
        assert!(!has_button(&menu, "Remove from Group")?);
    }
    Ok(())
}

#[test]
fn grouped_tab_keeps_create_submenu_even_without_addable_groups() -> TestResult {
    for id in ["g", "demo"] {
        let case = fixture::case_with_group(Some(0), false, id, "Group")?;
        let mut scenario = Scenario::from_case(case)?;
        let menu = scenario.open_tab_menu()?;
        assert!(!has_button(&menu, "Create New Group")?);
        assert!(has_button(&menu, "Remove from Group")?);
        let submenu = scenario.open_group_submenu(&menu)?;
        assert!(has_button(&submenu, "Create New Group")?);
        assert!(!has_button(&submenu, "Group")?);
    }
    Ok(())
}

#[test]
fn create_precedes_existing_candidate_and_click_runs_real_owner() -> TestResult {
    let case = fixture::case_with_setup(Some(0), false, |owner| {
        let mut groups = owner.context.groups.groups().to_vec();
        groups[0].members.clear();
        owner.context.groups = crate::TextTabGroups::new(groups);
        Ok(())
    })?;
    let mut scenario = Scenario::from_case(case)?;
    let before = scenario.owner.borrow().view().groups.groups().to_vec();
    click_create(&mut scenario)?;
    assert_eq!(scenario.owner.borrow().view().groups.groups(), before);
    assert_eq!(
        scenario.owner.borrow().pending_tab_group_creation(),
        Some(scenario.path.as_path())
    );
    assert!(
        scenario
            .owner
            .borrow()
            .pending_inline_rename_group()
            .is_none()
    );
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    assert!(scenario.provider.advance_workspace_update()?);
    creation::assert_created(&scenario)
}

fn click_create(scenario: &mut Scenario) -> TestResult {
    let menu = scenario.open_tab_menu()?;
    let submenu = scenario.open_group_submenu(&menu)?;
    let create = unique_center(&submenu, "Create New Group", egui::accesskit::Role::Button)?;
    let candidate = close_scope::menu_button_center(&submenu, "Group", "a.md")?;
    assert!(create.y < candidate.y);
    click(
        &scenario.context,
        &mut scenario.root,
        create,
        egui::PointerButton::Primary,
    )?;
    Ok(())
}

#[test]
fn pinned_tab_has_no_group_actions() -> TestResult {
    let case = fixture::case_with_setup(Some(0), false, |owner| {
        owner.toggle_pin(0)?.binding_epoch?;
        Ok(())
    })?;
    let mut scenario = Scenario::from_case(case)?;
    let menu = scenario.open_tab_menu()?;
    for name in ["Create New Group", "Add to Group", "Remove from Group"] {
        assert!(!has_button(&menu, name)?);
    }
    Ok(())
}
