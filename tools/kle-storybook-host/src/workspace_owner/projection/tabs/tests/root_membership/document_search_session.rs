#![cfg(test)]

use super::{Scenario, TestResult, click, drive, unique_center};
use crate::search_navigation::rendered_root_tests::support::render;
use katana_language_editor::HostProjectionProvider;

#[path = "document_search_session/transport.rs"]
mod transport;

#[test]
fn retained_root_document_search_session_follows_active_document() -> TestResult {
    let mut case = Scenario::new()?;
    open_search(&mut case)?;
    click_search_control(&mut case, "Regular expression")?;
    enter_text(&mut case, "Find", "i|0")?;
    enter_text(&mut case, "Replace with", "replacement")?;
    click_search_control(&mut case, "Match case")?;
    assert_search(&case, 2, Some(0))?;
    click_search_control(&mut case, "Next match")?;
    assert_search(&case, 2, Some(1))?;
    select_tab(&mut case, "b.md", 2)?;
    assert_search(&case, 1, Some(0))?;
    assert_ax_values(&mut case, "i|0", "replacement")?;
    select_tab(&mut case, "a.md", 0)?;
    assert_search(&case, 2, Some(0))?;
    assert_ax_values(&mut case, "i|0", "replacement")
}

#[test]
fn retained_root_document_search_rejects_old_document_frame() -> TestResult {
    let mut case = Scenario::new()?;
    open_search(&mut case)?;
    enter_text(&mut case, "Find", "file")?;
    focus(&mut case, "Find")?;
    case.provider.reset_prepared_activity();
    let (old, _) = render::render(
        &case.context,
        &mut case.root,
        vec![egui::Event::Text("x".into())],
    )?;
    assert_old_frame_prepared(&case)?;
    let log = case.provider.effect_log()?;
    let _ = log.drain();
    select_tab(&mut case, "b.md", 2)?;
    let before = case.owner.borrow().view().search?.ok_or("search")?.query;
    verify_old_frame_rejection(old, &log, &case, &before)?;
    assert_ax_values(&mut case, "file", "")
}

fn assert_old_frame_prepared(case: &Scenario) -> TestResult {
    assert!(case.provider.prepared_activity());
    assert_eq!(
        case.owner.borrow().view().search?.ok_or("search")?.query,
        "file"
    );
    Ok(())
}

fn verify_old_frame_rejection(
    old: katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    log: &crate::WorkspaceEffectLog,
    case: &Scenario,
    before: &str,
) -> TestResult {
    transport::deliver(old)?;
    assert!(matches!(
        log.drain().as_slice(),
        [crate::WorkspaceEffectOutcome::Rejected(
            crate::WorkspaceRejection::BindingChanged
        )]
    ));
    assert_eq!(
        case.owner.borrow().view().search?.ok_or("search")?.query,
        before
    );
    assert_eq!(before, "file");
    Ok(())
}

fn synchronize(case: &mut Scenario) -> TestResult {
    let lease = case
        .provider
        .synchronize_lease()
        .map_err(|error| format!("{error:?}"))?;
    case.root
        .synchronize_with_lease(lease)
        .map_err(|error| format!("{error:?}"))?;
    Ok(())
}

fn open_search(case: &mut Scenario) -> TestResult {
    let output = drive(&case.context, &mut case.root, Vec::new())?;
    let point = unique_center(&output, "Search", egui::accesskit::Role::Button)?;
    transport::click(case, point)?;
    synchronize(case)
}

fn enter_text(case: &mut Scenario, label: &str, value: &str) -> TestResult {
    focus(case, label)?;
    transport::deliver_input(case, vec![egui::Event::Text(value.to_owned())])?;
    synchronize(case)
}

fn focus(case: &mut Scenario, label: &str) -> TestResult {
    let output = drive(&case.context, &mut case.root, Vec::new())?;
    let point = unique_center(&output, label, egui::accesskit::Role::TextInput)?;
    click(
        &case.context,
        &mut case.root,
        point,
        egui::PointerButton::Primary,
    )?;
    Ok(())
}

fn click_search_control(case: &mut Scenario, label: &str) -> TestResult {
    let output = drive(&case.context, &mut case.root, Vec::new())?;
    let tree = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AX tree")?;
    let mut roles = tree
        .nodes
        .iter()
        .filter(|(_, node)| super::ax_diagnostic::node_label(node) == Some(label))
        .map(|(_, node)| node.role());
    let role = roles.next().ok_or("search control missing")?;
    assert!(roles.next().is_none(), "search control must be unique");
    let point = unique_center(&output, label, role)?;
    transport::click(case, point)?;
    synchronize(case)
}

fn select_tab(case: &mut Scenario, label: &str, expected: usize) -> TestResult {
    let output = drive(&case.context, &mut case.root, Vec::new())?;
    let point = unique_center(&output, label, egui::accesskit::Role::Button)?;
    click(
        &case.context,
        &mut case.root,
        point,
        egui::PointerButton::Primary,
    )?;
    assert!(case.provider.advance_workspace_update()?);
    assert_eq!(case.owner.borrow().view().raw_active_index, Some(expected));
    synchronize(case)
}

fn assert_search(case: &Scenario, count: usize, active: Option<usize>) -> TestResult {
    let owner = case.owner.borrow();
    let view = owner.view();
    let search = view.search?.ok_or("active search unavailable")?;
    assert!(search.visible && search.case_sensitive);
    assert!(search.regex && !search.whole_word);
    assert_eq!(search.query, "i|0");
    assert_eq!(search.replacement, "replacement");
    assert_eq!(search.matches.as_ref().map(Vec::len), Some(count));
    assert_eq!(search.active_index, active);
    assert!(search.validation_error.is_none());
    Ok(())
}

fn assert_ax_values(case: &mut Scenario, query: &str, replacement: &str) -> TestResult {
    let output = drive(&case.context, &mut case.root, Vec::new())?;
    for (label, value) in [("Find", query), ("Replace with", replacement)] {
        unique_center(&output, label, egui::accesskit::Role::TextInput)?;
        let tree = output
            .platform_output
            .accesskit_update
            .as_ref()
            .ok_or("missing AX tree")?;
        let mut nodes = tree.nodes.iter().filter_map(|(_, node)| {
            (node.role() == egui::accesskit::Role::TextInput
                && super::ax_diagnostic::node_label(node) == Some(label))
            .then_some(node)
        });
        let node = nodes.next().ok_or("search input missing")?;
        assert!(nodes.next().is_none(), "search input must be unique");
        assert_eq!(node_value(node), Some(value));
    }
    Ok(())
}

fn node_value(node: &egui::accesskit::Node) -> Option<&str> {
    node.value()
}
