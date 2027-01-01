use super::super::RetainedTabSession;
use super::support::{Case, Kind, TestResult};
use crate::{GroupLifecycleAction, TextTabGroups, WorkspaceLeaseProvider};
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::{
    TabStripProposal, TabStripProposalOrigin, TabStripProposalPortError, TabStripProposalPortHandle,
};
use std::rc::Rc;

#[path = "stale_catalog/interleaved.rs"]
mod interleaved;
#[path = "stale_catalog/model_generation.rs"]
mod model_generation;
#[path = "stale_catalog/stale_assertions.rs"]
mod stale_assertions;
use stale_assertions::{assert_fresh_session, assert_old_projection_logged, assert_stale, capture};

#[test]
fn changed_catalog_rejects_queued_actions() -> TestResult {
    for kind in [Kind::Rename, Kind::Recolor, Kind::Ungroup, Kind::Close] {
        let mut case = Case::new()?;
        let proposal = case.operation(kind);
        case.forward(1, proposal)
            .map_err(|error| format!("proposal: {error:?}"))?;
        let session = case
            .owner
            .borrow()
            .projection
            .retained_tabs
            .clone()
            .ok_or("missing retained session")?;
        let mut groups = case.owner.borrow().view().groups.groups().to_vec();
        groups[0].name = "External".into();
        case.owner.borrow_mut().context.groups = TextTabGroups::new(groups.clone());
        assert!(matches!(
            case.owner.borrow_mut().apply_pending_group_popup_action(),
            Err(crate::GroupPopupApplyError::ProjectionChanged)
        ));
        assert!(!session.active.get());
        assert_eq!(case.owner.borrow().view().groups.groups(), groups);
    }
    Ok(())
}

#[test]
fn old_queued_action_does_not_invalidate_fresh_session() -> TestResult {
    for kind in [Kind::Rename, Kind::Recolor, Kind::Ungroup, Kind::Close] {
        let mut case = setup_old_action(kind)?;
        let fresh = issue_fresh(&mut case)?;
        assert_stale(&mut case, &fresh)?;
        forward_fresh(&mut case, &fresh, kind)?;
    }
    Ok(())
}

#[test]
fn old_port_delivery_rejects_without_invalidating_fresh_session() -> TestResult {
    for kind in [Kind::Rename, Kind::Recolor, Kind::Ungroup, Kind::Close] {
        let mut case = Case::new()?;
        let fresh = assert_old_port_delivery(&mut case, kind)?;
        forward_fresh(&mut case, &fresh, kind)?;
    }
    Ok(())
}

fn assert_old_port_delivery(case: &mut Case, kind: Kind) -> TestResult<Rc<RetainedTabSession>> {
    let mut old_port = case.port.clone();
    let correlation = case.correlation.clone();
    let operation = case.operation(kind);
    apply_external_recolor(case)?;
    let fresh = issue_fresh(case)?;
    let binding = case.owner.borrow().binding_stamp()?;
    let before = capture(case)?;
    let log = WorkspaceLeaseProvider::new(Rc::clone(&case.owner)).tab_effect_log()?;
    log.drain();
    let delivery = old_port.forward_once(
        TabStripProposal::new(2, correlation, operation)
            .with_origin(TabStripProposalOrigin::GroupPopup),
    );
    assert_eq!(delivery, Err(TabStripProposalPortError::Rejected));
    assert_eq!(capture(case)?, before);
    assert!(case.owner.borrow().pending_group_popup_action().is_none());
    assert!(case.owner.borrow().accepts_binding(&binding)?);
    assert_old_projection_logged(&log);
    assert_fresh_session(case, &fresh);
    Ok(fresh)
}

fn apply_external_recolor(case: &mut Case) -> TestResult {
    let external =
        case.owner
            .borrow_mut()
            .apply_group_lifecycle(GroupLifecycleAction::Recolor {
                id: "g".into(),
                color_hex: "#445566".into(),
            })?;
    external.binding_epoch?;
    assert!(!external.outcome?.has_failed());
    Ok(())
}

fn setup_old_action(kind: Kind) -> TestResult<Case> {
    let mut case = Case::new()?;
    let stale_operation = case.operation(kind);
    case.forward(1, stale_operation)
        .map_err(|error| format!("stale proposal: {error:?}"))?;
    apply_external_recolor(&mut case)?;
    Ok(case)
}

fn issue_fresh(case: &mut Case) -> TestResult<Rc<RetainedTabSession>> {
    let mut provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    provider
        .synchronize_lease()
        .map_err(|error| format!("synchronize: {error:?}"))?;
    let fresh = case
        .owner
        .borrow()
        .projection
        .retained_tabs
        .clone()
        .ok_or("missing fresh session")?;
    assert!(fresh.matches_owner(&case.owner.borrow()));
    Ok(fresh)
}

fn capture_fresh_transport(case: &mut Case, fresh: &Rc<RetainedTabSession>) -> TestResult {
    let port = fresh.port.borrow();
    let catalog = &port.as_ref().ok_or("missing fresh catalog")?.catalog;
    let group = catalog
        .groups
        .first()
        .ok_or("missing fresh group")?
        .target
        .clone();
    let swatch = catalog
        .colors
        .first()
        .ok_or("missing fresh swatch")?
        .target
        .clone();
    let issued = super::super::drag_catalog::IssuedDragCatalog::new(&case.owner.borrow(), catalog)
        .map_err(|error| format!("issued catalog: {error:?}"))?;
    drop(port);
    case.group = group;
    case.swatch = swatch;
    case.correlation = fresh.correlation.clone();
    let owner = case.owner.borrow();
    case.port = TabStripProposalPortHandle::new(super::super::transport::LeasePort::new(
        Rc::clone(fresh),
        owner.projection.revision,
        owner.inline_rename_request_generation,
        issued,
    ));
    Ok(())
}

fn forward_fresh(case: &mut Case, fresh: &Rc<RetainedTabSession>, kind: Kind) -> TestResult {
    assert!(fresh.matches_owner(&case.owner.borrow()));
    capture_fresh_transport(case, fresh)?;
    case.forward(3, case.operation(kind))
        .map_err(|error| format!("fresh proposal: {error:?}"))?;
    apply_fresh(case, kind)
}

fn apply_fresh(case: &mut Case, kind: Kind) -> TestResult {
    let applied = case
        .owner
        .borrow_mut()
        .apply_pending_group_popup_action()?
        .ok_or("fresh proposal was not accepted")?;
    applied.binding_epoch?;
    assert!(!applied.outcome?.has_failed());
    let groups = case.owner.borrow().view().groups.groups().to_vec();
    match kind {
        Kind::Rename => assert_eq!(groups[0].name, "First"),
        Kind::Recolor => assert_eq!(groups[0].color_hex, "#4A90D9"),
        Kind::Ungroup | Kind::Close => assert!(groups.is_empty()),
    }
    let after_apply = capture(case)?;
    assert!(
        case.owner
            .borrow_mut()
            .apply_pending_group_popup_action()?
            .is_none()
    );
    assert_eq!(capture(case)?, after_apply);
    Ok(())
}
