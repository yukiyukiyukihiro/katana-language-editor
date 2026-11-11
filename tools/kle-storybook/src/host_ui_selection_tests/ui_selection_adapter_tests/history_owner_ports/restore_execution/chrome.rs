#![cfg(test)]

use super::*;
use crate::root_runtime::StorybookGenericRootForwarder;
use kle_storybook_host::{WorkspaceAppOwner, WorkspaceTabOutcome, WorkspaceTabRejection};

const ACTIVE_LABEL: &str = "owner.md";
const INACTIVE_LABEL: &str = "neighbor.md";

pub(super) fn assert_current_tab_retained(fixture: &mut Fixture) -> TestResult {
    let tree = render_current(&fixture.context, &mut fixture.editor)?;
    assert_expected_tabs(&tree)
}

pub(super) fn assert_tab_dispatch_accepted(fixture: &mut Fixture) -> TestResult {
    assert_tab_dispatch_accepted_on(
        &fixture.context,
        &mut fixture.editor,
        &fixture.provider,
        &fixture.owner,
    )
}

pub(super) fn assert_tab_dispatch_accepted_on(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>,
    provider: &WorkspaceLeaseProvider,
    owner: &std::rc::Rc<std::cell::RefCell<WorkspaceAppOwner>>,
) -> TestResult {
    let tree = render_current(context, editor)?;
    assert_expected_tabs(&tree)?;
    let position = tab_position(&tree, egui::accesskit::Role::Button, INACTIVE_LABEL)?;
    let log = provider.tab_effect_log().map_err(adapter_error)?;
    log.drain();
    click_tab(context, editor, position)?;
    let outcomes = log.drain();
    assert_dispatch_outcomes(&outcomes)?;
    assert!(provider.advance_workspace_update()?);
    assert!(!provider.advance_workspace_update()?);
    assert!(matches!(
        owner.borrow().view().active,
        kle_storybook_host::ActiveDocumentView::Text { ref path, .. }
            if path.file_name().is_some_and(|name| name == "neighbor.md")
    ));
    Ok(())
}

fn assert_expected_tabs(tree: &egui::accesskit::TreeUpdate) -> TestResult {
    let active = has_role_label(tree, egui::accesskit::Role::Label, ACTIVE_LABEL);
    let inactive = has_role_label(tree, egui::accesskit::Role::Button, INACTIVE_LABEL);
    if !(active && inactive) {
        let observed: Vec<_> = tree
            .nodes
            .iter()
            .map(|(_, node)| (node.role(), node.label()))
            .collect();
        return Err(format!(
            "expected active Label {ACTIVE_LABEL:?} and inactive Button {INACTIVE_LABEL:?}; observed roles/labels: {observed:?}"
        ).into());
    }
    Ok(())
}

fn has_role_label(
    tree: &egui::accesskit::TreeUpdate,
    role: egui::accesskit::Role,
    label: &str,
) -> bool {
    tree.nodes
        .iter()
        .any(|(_, node)| node.role() == role && node.label() == Some(label))
}

fn tab_position(
    tree: &egui::accesskit::TreeUpdate,
    role: egui::accesskit::Role,
    label: &str,
) -> TestResult<egui::Pos2> {
    let bounds = tree
        .nodes
        .iter()
        .find_map(|(_, node)| {
            (node.role() == role && node.label() == Some(label))
                .then(|| node.bounds())
                .flatten()
        })
        .ok_or_else(|| format!("actual {role:?} tab {label:?} bounds missing"))?;
    Ok(egui::pos2(
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    ))
}

fn click_tab(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>,
    position: egui::Pos2,
) -> TestResult {
    for events in [
        vec![egui::Event::PointerMoved(position)],
        vec![egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        }],
        vec![egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    ] {
        render_events(context, editor, events)?;
    }
    Ok(())
}

fn assert_dispatch_outcomes(outcomes: &[WorkspaceTabOutcome]) -> TestResult {
    assert!(
        !outcomes.iter().any(|outcome| matches!(
            outcome,
            WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::OldProjection)
        )),
        "inactive tab dispatch must not use an old projection: {outcomes:?}"
    );
    assert!(
        outcomes
            .iter()
            .any(|outcome| matches!(outcome, WorkspaceTabOutcome::SelectionQueued(_))),
        "inactive tab click must enqueue a real selection effect: {outcomes:?}"
    );
    Ok(())
}

fn render_current(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>,
) -> TestResult<egui::accesskit::TreeUpdate> {
    render_events(context, editor, Vec::new())
}

fn render_events(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>,
    events: Vec<egui::Event>,
) -> TestResult<egui::accesskit::TreeUpdate> {
    context.enable_accesskit();
    let mut input = egui::RawInput::default();
    support::set_viewport(&mut input);
    input.events = events;
    let mut results = Vec::new();
    let mut output = context.run_ui(input, |ui| results.push(show_retained(editor, ui)));
    let completed = output.platform_output.num_completed_passes;
    let tree = output.platform_output.accesskit_update.take();
    output.drop_without_applying_deltas();
    let receipt =
        crate::test_support_frame_results::finish(results, completed).map_err(adapter_error)?;
    assert!(receipt.consumed_once());
    tree.ok_or_else(|| "retained root AccessKit update missing".into())
}

fn show_retained(
    editor: &mut EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>,
    ui: &mut egui::Ui,
) -> Result<katana_language_editor_egui::KucRootBindingReceipt, String> {
    editor
        .show_current_and_forward_once(ui, &mut StorybookGenericRootForwarder::default())
        .map_err(|error| format!("retained root draw: {error:?}"))
}

fn adapter_error(value: impl std::fmt::Debug) -> std::io::Error {
    std::io::Error::other(format!("{value:?}"))
}
