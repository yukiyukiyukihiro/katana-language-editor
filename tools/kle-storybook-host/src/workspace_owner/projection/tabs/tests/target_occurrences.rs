#![cfg(test)]

use super::{TabCatalog, TestResult, fixture};
use crate::search_navigation::rendered_root_tests::support::render::render;
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootFactory;
use std::rc::Rc;
use uuid::Uuid;

fn duplicate_case() -> TestResult<super::Case> {
    fixture::case_with_setup(Some(0), false, |owner| {
        let group = owner
            .context
            .groups
            .groups()
            .first()
            .ok_or("fixture group missing")?
            .clone();
        owner.context.groups = crate::TextTabGroups::new(vec![group.clone(), group]);
        Ok(())
    })
}

fn duplicate_catalog() -> TestResult<TabCatalog> {
    let case = duplicate_case()?;
    let catalog = TabCatalog::new(&case.owner.borrow())?;
    Ok(catalog)
}

#[test]
fn normal_catalog_distinguishes_duplicate_group_and_record_occurrences() -> TestResult {
    let catalog = duplicate_catalog()?;

    assert_eq!(catalog.groups[0].id, catalog.groups[1].id);
    assert_ne!(catalog.groups[0].target, catalog.groups[1].target);
    assert_eq!(catalog.tabs[0].identity, catalog.tabs[1].identity);
    assert_ne!(catalog.tabs[0].target, catalog.tabs[1].target);
    Ok(())
}

#[test]
fn generation_bound_targets_are_stable_for_the_same_generation() -> TestResult {
    let generation = Uuid::new_v4();
    let case = duplicate_case()?;
    let mut first = TabCatalog::new(&case.owner.borrow())?;
    let mut second = TabCatalog::new(&case.owner.borrow())?;
    first.bind_generation(generation)?;
    second.bind_generation(generation)?;

    assert_eq!(first.tabs[0].target, second.tabs[0].target);
    assert_eq!(first.tabs[1].target, second.tabs[1].target);
    assert_eq!(first.groups[0].target, second.groups[0].target);
    assert_eq!(first.groups[1].target, second.groups[1].target);
    assert_ne!(first.tabs[0].target, first.tabs[1].target);
    assert_ne!(first.groups[0].target, first.groups[1].target);
    Ok(())
}

#[test]
fn generation_bound_targets_change_with_generation() -> TestResult {
    let case = duplicate_case()?;
    let mut first = TabCatalog::new(&case.owner.borrow())?;
    let mut second = TabCatalog::new(&case.owner.borrow())?;
    first.bind_generation(Uuid::new_v4())?;
    second.bind_generation(Uuid::new_v4())?;

    assert_ne!(first.tabs[0].target, second.tabs[0].target);
    assert_ne!(first.groups[0].target, second.groups[0].target);
    Ok(())
}

#[test]
fn normal_provider_duplicate_occurrences_form_valid_root() -> TestResult {
    let case = duplicate_case()?;
    let before = case.owner.borrow().view().groups.groups().to_vec();
    let mut provider = crate::WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    let lease = provider
        .retain_lease()
        .map_err(|error| format!("duplicate occurrence lease: {error:?}"))?;
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .map_err(|error| error.to_string())?;
    let context = egui::Context::default();
    context.enable_accesskit();
    let (_, output) = render(&context, &mut root, Vec::new())?;
    let tree = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing real AccessKit tree")?;
    assert_two_visible_occurrences(tree, "Group", egui::accesskit::Role::Button);
    assert_two_visible_occurrences(tree, "a.md", egui::accesskit::Role::Label);
    assert_eq!(case.owner.borrow().view().groups.groups(), before);
    Ok(())
}

fn assert_two_visible_occurrences(
    tree: &egui::accesskit::TreeUpdate,
    label: &str,
    role: egui::accesskit::Role,
) {
    let occurrences = visible_occurrences(tree, label, role);
    assert_eq!(
        occurrences.len(),
        2,
        "expected two visible {role:?} nodes named {label:?}"
    );
    assert_ne!(occurrences[0].id, occurrences[1].id);
    assert_ne!(
        occurrences[0].left, occurrences[1].left,
        "duplicate occurrences must occupy distinct x positions"
    );
}

struct VisibleOccurrence<Id> {
    id: Id,
    left: f64,
}

fn visible_occurrences(
    tree: &egui::accesskit::TreeUpdate,
    label: &str,
    role: egui::accesskit::Role,
) -> Vec<VisibleOccurrence<impl Copy + PartialEq + std::fmt::Debug>> {
    tree.nodes
        .iter()
        .filter_map(|(id, node)| {
            if node.role() != role || node.label() != Some(label) {
                return None;
            }
            let bounds = node.bounds()?;
            (bounds.x0.is_finite()
                && bounds.x1.is_finite()
                && bounds.y0.is_finite()
                && bounds.y1.is_finite()
                && bounds.x0 < bounds.x1
                && bounds.y0 < bounds.y1)
                .then_some(VisibleOccurrence {
                    id: *id,
                    left: bounds.x0,
                })
        })
        .collect()
}
