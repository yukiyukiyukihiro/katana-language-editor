#![cfg(test)]

use super::{
    Fixture, TestResult, assert_persisted, header_position, pointer_input, saved_session, setup,
    tab_receipts,
};
use crate::functional_cases::{ORIGINAL, SECONDARY};
use crate::functional_input::ObservedFrame;
use crate::functional_run::FunctionalRunState;
use crate::host_types::StorybookHost;
use egui::accesskit::Role;
use kle_storybook_host::GroupLifecycleAction;

const MEMBER: &str = "second.md";
#[test]
fn storybook_root_collapse_then_expand_preserves_active_tab_and_session_bytes() -> TestResult {
    let (mut fixture, group, before) = setup()?;
    let collapsed = toggle(&mut fixture, &group, before, Some(Role::Label))?;
    assert_member_role(&collapsed, None)?;
    assert_persisted(&fixture, &group)?;
    let expanded = toggle(&mut fixture, &group, before + 2, None)?;
    assert_member_role(&expanded, Some(Role::Button))?;
    let identity = collapsed
        .root_identity()
        .ok_or("collapse root identity missing")?;
    assert_eq!(expanded.root_identity(), Some(identity));
    assert_saved_expansion(&fixture, &group)?;
    reopen_expanded_workspace(&fixture, &group)
}

pub(super) fn toggle(
    fixture: &mut Fixture,
    group: &str,
    before: usize,
    member: Option<Role>,
) -> TestResult<ObservedFrame<()>> {
    let initial = saved_session(fixture)?;
    let queued = click_header(fixture)?;
    assert_member_role(&queued, member)?;
    assert_eq!(
        fixture.owner.try_borrow()?.pending_group_popup_action(),
        Some(&GroupLifecycleAction::ToggleCollapse { id: group.into() })
    );
    assert_eq!(saved_session(fixture)?, initial);
    assert_eq!(tab_receipts(&fixture.host), before + 1);
    let applied = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    assert!(
        fixture
            .owner
            .try_borrow()?
            .pending_group_popup_action()
            .is_none()
    );
    assert_eq!(tab_receipts(&fixture.host), before + 2);
    assert_toggle_pair(fixture, before, group)?;
    Ok(applied)
}

pub(super) fn click_header(fixture: &mut Fixture) -> TestResult<ObservedFrame<()>> {
    let pos = header_position(fixture)?;
    fixture
        .host
        .input_frame(pointer_input(pos, true), |_| Ok(()))?;
    Ok(fixture
        .host
        .input_observed_frame(pointer_input(pos, false), |_| Ok(()))?)
}

pub(super) fn assert_saved_expansion(fixture: &Fixture, group: &str) -> TestResult {
    let session = saved_session(fixture)?;
    assert_eq!(
        session["active_path"],
        serde_json::to_value(fixture.root.join("document.md"))?
    );
    assert_eq!(session["groups"][0]["id"], group);
    assert_eq!(session["groups"][0]["collapsed"], false);
    assert_eq!(fixture.owner.try_borrow()?.view().raw_active_index, Some(0));
    assert_document_bytes(fixture)
}

fn reopen_expanded_workspace(fixture: &Fixture, group: &str) -> TestResult {
    let mut reopened = StorybookHost::functional_workspace(&fixture.root)?;
    let frame = reopened.input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    assert_member_role(&frame, Some(Role::Button))?;
    let workspace = reopened
        .workspace
        .as_ref()
        .ok_or("reopened workspace missing")?;
    let owner = workspace.owner.try_borrow()?;
    let view = owner.view();
    assert_eq!(view.raw_active_index, Some(0));
    assert!(
        matches!(view.active, kle_storybook_host::ActiveDocumentView::Text { path, .. }
        if path == fixture.root.join("document.md"))
    );
    let groups = view.groups.groups();
    let [restored] = groups else {
        return Err("expected one persisted group".into());
    };
    assert_eq!(restored.id, group);
    assert!(!restored.collapsed);
    assert_eq!(
        restored.members,
        [fixture.root.join(MEMBER).to_string_lossy()]
    );
    assert_document_bytes(fixture)
}

fn assert_document_bytes(fixture: &Fixture) -> TestResult {
    assert_eq!(
        std::fs::read(fixture.root.join("document.md"))?,
        ORIGINAL.as_bytes()
    );
    assert_eq!(
        std::fs::read(fixture.root.join(MEMBER))?,
        SECONDARY.as_bytes()
    );
    Ok(())
}

pub(super) fn assert_member_role(
    frame: &crate::functional_input::ObservedFrame<()>,
    expected: Option<egui::accesskit::Role>,
) -> TestResult {
    let tree = frame.accesskit.as_ref().ok_or("frame has no AX tree")?;
    let roles = tree
        .nodes
        .iter()
        .filter(|(_, node)| node.label() == Some(MEMBER))
        .map(|(_, node)| node.role())
        .collect::<Vec<_>>();
    assert_eq!(roles, expected.into_iter().collect::<Vec<_>>());
    Ok(())
}

fn assert_toggle_pair(fixture: &Fixture, before: usize, group: &str) -> TestResult {
    let records = fixture
        .host
        .diagnostics
        .delivered()
        .into_iter()
        .filter_map(|sample| {
            match &sample.record {
                crate::host_types_runtime::host_workspace::diagnostics::DiagnosticRecord::TabEffect {
                    receipt,
                    ..
                } => Some(receipt),
                _ => None,
            }
        })
        .skip(before)
        .collect::<Vec<_>>();
    assert!(matches!(
        records.as_slice(),
        [queued, applied]
            if queued.queued_collapse_key() == Some(group)
                && applied.group_save_outcome().is_some_and(|operation|
                    operation.binding_epoch.is_ok()
                        && operation.outcome.as_ref().is_ok_and(|save| !save.has_failed()))
    ));
    Ok(())
}
