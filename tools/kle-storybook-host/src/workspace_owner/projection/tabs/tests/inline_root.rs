#![cfg(test)]

use super::super::{TabCatalog, WorkspaceTabPort, fixture};
use super::{Scenario, TestResult, drive};
use katana_language_editor::HostProjectionProvider;

#[path = "inline_root/rearm.rs"]
mod rearm;

#[path = "inline_root/candidate_phase.rs"]
mod candidate_phase;

fn project_candidate(scenario: &mut Scenario, offered: Option<bool>) -> TestResult {
    let lease = scenario
        .provider
        .synchronize_lease()
        .map_err(|error| format!("lease: {error:?}"))?;
    let borrowed = scenario.owner.borrow();
    let mut catalog = TabCatalog::new(&borrowed)?;
    if let Some(offered) = offered {
        catalog.groups[0].rename_offered = offered;
    }
    let tabs = WorkspaceTabPort::lease(
        &scenario.owner,
        borrowed.binding_stamp()?,
        borrowed.projection.revision,
        catalog,
        scenario.log.clone(),
    );
    drop(borrowed);
    scenario
        .root
        .synchronize_with_lease(lease.with_tab_strip(tabs))
        .map_err(|error| error.to_string())?;
    Ok(())
}

#[test]
fn test_candidate_port_projection_opens_group_name_editor() -> TestResult {
    let case = fixture::case_with_setup(Some(0), false, |owner| {
        owner.pending_inline_rename_group = Some("g".into());
        Ok(())
    })?;
    let mut scenario = Scenario::from_case(case)?;
    project_candidate(&mut scenario, None)?;
    candidate_phase::enabled_candidate(&mut scenario, "Group")?;
    candidate_phase::delivered_candidate(&mut scenario, "Group")?;
    assert_eq!(scenario.owner.borrow().pending_inline_rename_group(), None);
    assert!(scenario.log.drain().is_empty());
    Ok(())
}

fn assert_editor(output: &egui::FullOutput, name: &str, expected: bool) -> TestResult {
    let tree: &egui::accesskit::TreeUpdate = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AX tree")?;
    assert_editor_in_tree(tree, name, expected)
}

fn assert_editor_in_tree(
    tree: &egui::accesskit::TreeUpdate,
    name: &str,
    expected: bool,
) -> TestResult {
    let editors = tree
        .nodes
        .iter()
        .filter_map(|(id, node)| {
            (node.role() == egui::accesskit::Role::TextInput && node.label() == Some("Group name"))
                .then_some((id, node.value()))
        })
        .collect::<Vec<_>>();
    assert_eq!(editors.len(), usize::from(expected));
    if let [(id, value)] = editors.as_slice() {
        assert_eq!(*value, Some(name));
        assert_eq!(**id, tree.focus);
    }
    Ok(())
}
