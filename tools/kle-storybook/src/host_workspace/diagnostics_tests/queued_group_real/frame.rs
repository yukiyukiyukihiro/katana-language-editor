#![cfg(test)]

use super::{Scenario, TestResult, WorkspaceLifecycle};
use crate::root_runtime::StorybookGenericRootForwarder;
use katana_language_editor_egui::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame,
    EguiTextCommandSurfaceRootFactory,
};
use kle_storybook_host::{GroupLifecycleAction, TextTabGroup};

pub(super) fn create_group(workspace: &WorkspaceLifecycle) -> TestResult<String> {
    let document = workspace
        .owner
        .borrow()
        .view()
        .documents
        .first()
        .ok_or("document")?
        .path
        .clone();
    let operation = workspace.owner.borrow_mut().create_group_and_open(
        "Group".into(),
        "#4A90D9".into(),
        vec![document],
    )?;
    operation.binding_epoch?;
    Ok(operation.outcome.group_id)
}

pub(super) fn revoke(scenario: &Scenario) -> TestResult<Vec<TextTabGroup>> {
    let external = scenario
        .workspace
        .owner
        .borrow_mut()
        .apply_group_lifecycle(GroupLifecycleAction::Recolor {
            id: scenario.group.clone(),
            color_hex: "#4AD97A".into(),
        })?;
    external.binding_epoch?;
    assert!(!external.outcome?.has_failed());
    Ok(scenario
        .workspace
        .owner
        .borrow()
        .view()
        .groups
        .groups()
        .to_vec())
}

pub(super) fn retain_root(
    workspace: &WorkspaceLifecycle,
) -> TestResult<EguiTextCommandSurfaceHostRoot> {
    let lease = workspace
        .provider()
        .retain_lease()
        .map_err(|e| format!("lease: {e:?}"))?;
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .map_err(|e| format!("root: {e:?}").into())
}

pub(super) fn forward_frame(frame: EguiTextCommandSurfaceHostRootFrame) -> Result<(), String> {
    frame
        .forward_events_once(&mut StorybookGenericRootForwarder::default())
        .map(|_| ())
        .map_err(|error| format!("forward: {error:?}"))
}

pub(super) fn center(output: &egui::FullOutput, label: &str) -> TestResult<egui::Pos2> {
    let tree = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AX tree")?;
    let mut nodes = tree.nodes.iter().filter(|(_, node)| {
        node.role() == egui::accesskit::Role::Button
            && node.label() == Some(label)
            && !node.is_disabled()
    });
    let rect = nodes
        .next()
        .and_then(|(_, node)| node.bounds())
        .ok_or("missing button")?;
    assert!(nodes.next().is_none());
    Ok(egui::pos2(
        ((rect.x0 + rect.x1) / 2.0) as f32,
        ((rect.y0 + rect.y1) / 2.0) as f32,
    ))
}
