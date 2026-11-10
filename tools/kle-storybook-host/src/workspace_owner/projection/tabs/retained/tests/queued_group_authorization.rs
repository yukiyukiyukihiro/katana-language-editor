use crate::{GroupLifecycleAction, TextTabGroups};
use katana_ui_core::egui::text_command_surface::{TabStripProposal, TabStripProposalPortError};

#[path = "queued_group_authorization/delivery_faults.rs"]
mod delivery_faults;
#[path = "queued_group_authorization/save_failure.rs"]
mod save_failure;
#[path = "queued_group_authorization/stale_catalog.rs"]
mod stale_catalog;
#[path = "queued_group_authorization/support.rs"]
mod support;
use support::{Case, Kind, TestResult};

#[test]
fn normal_port_applies_each_selected_group_action() -> TestResult {
    for kind in [Kind::Rename, Kind::Recolor, Kind::Ungroup, Kind::Close] {
        let mut case = Case::new()?;
        let operation = case.operation(kind);
        case.forward(1, operation)
            .map_err(|error| format!("proposal: {error:?}"))?;
        let applied = case
            .owner
            .borrow_mut()
            .apply_pending_group_popup_action()?
            .ok_or("missing operation")?;
        applied.binding_epoch?;
        assert!(!applied.outcome?.has_failed());
        let owner = case.owner.borrow();
        let groups = owner.view().groups.groups().to_vec();
        match kind {
            Kind::Rename => assert_eq!(groups[0].name, "First"),
            Kind::Recolor => assert_eq!(groups[0].color_hex, "#4A90D9"),
            Kind::Ungroup | Kind::Close => assert!(groups.is_empty()),
        }
    }
    Ok(())
}

#[test]
fn ungroup_then_identical_recreation_revokes_each_queued_action() -> TestResult {
    for kind in [Kind::Rename, Kind::Recolor, Kind::Ungroup, Kind::Close] {
        let mut case = Case::new()?;
        let original = case.owner.borrow().view().groups.groups().to_vec();
        let operation = case.operation(kind);
        case.forward(1, operation)
            .map_err(|error| format!("proposal: {error:?}"))?;
        let removed = case
            .owner
            .borrow_mut()
            .apply_group_lifecycle(GroupLifecycleAction::Ungroup { id: "g".into() })?;
        removed.binding_epoch?;
        assert!(!removed.outcome?.has_failed());
        case.owner.borrow_mut().context.groups = TextTabGroups::new(original.clone());
        assert!(matches!(
            case.owner.borrow_mut().apply_pending_group_popup_action(),
            Err(crate::GroupPopupApplyError::ProjectionChanged)
        ));
        assert_eq!(case.owner.borrow().view().groups.groups(), original);
    }
    Ok(())
}

#[test]
fn replacement_winner_has_its_own_authorization() -> TestResult {
    let mut case = Case::new()?;
    for (nonce, kind) in [(1, Kind::Recolor), (2, Kind::Close), (3, Kind::Ungroup)] {
        let operation = case.operation(kind);
        case.forward(nonce, operation)
            .map_err(|error| format!("proposal: {error:?}"))?;
    }
    assert!(matches!(
        case.owner.borrow().pending_group_popup_action(),
        Some(GroupLifecycleAction::Close { .. })
    ));
    let applied = case
        .owner
        .borrow_mut()
        .apply_pending_group_popup_action()?
        .ok_or("missing operation")?;
    applied.binding_epoch?;
    assert!(!applied.outcome?.has_failed());
    assert_eq!(case.owner.borrow().view().documents.len(), 2);
    Ok(())
}

#[test]
fn semantic_replacement_does_not_inherit_port_authorization() -> TestResult {
    let mut case = Case::new()?;
    let operation = case.operation(Kind::Recolor);
    case.forward(1, operation)
        .map_err(|error| format!("proposal: {error:?}"))?;
    case.owner
        .borrow_mut()
        .queue_group_popup_action(GroupLifecycleAction::Close { id: "g".into() })?;
    let session = case
        .owner
        .borrow()
        .projection
        .retained_tabs
        .clone()
        .ok_or("missing session")?;
    session.invalidate();
    let applied = case
        .owner
        .borrow_mut()
        .apply_pending_group_popup_action()?
        .ok_or("missing operation")?;
    applied.binding_epoch?;
    assert!(!applied.outcome?.has_failed());
    assert_eq!(case.owner.borrow().view().documents.len(), 2);
    Ok(())
}

#[test]
fn binding_change_rejects_queued_action() -> TestResult {
    let mut case = Case::new()?;
    let operation = case.operation(Kind::Recolor);
    case.forward(1, operation)
        .map_err(|error| format!("proposal: {error:?}"))?;
    case.owner
        .borrow_mut()
        .select_document(&case.paths[2], crate::SelectionIntent::Foreground)?
        .binding_epoch?;
    assert!(matches!(
        case.owner.borrow_mut().apply_pending_group_popup_action(),
        Err(crate::GroupPopupApplyError::ProjectionChanged)
    ));
    assert_eq!(
        case.owner.borrow().view().groups.groups()[0].color_hex,
        "#112233"
    );
    Ok(())
}

#[test]
fn missing_owner_rejects_real_retained_port() -> TestResult {
    let case = Case::new()?;
    let operation = case.operation(Kind::Close);
    let Case {
        owner,
        mut port,
        correlation,
        ..
    } = case;
    let weak = std::rc::Rc::downgrade(&owner);
    drop(owner);
    assert!(weak.upgrade().is_none());
    assert_eq!(
        port.forward_once(TabStripProposal::new(1, correlation, operation)),
        Err(TabStripProposalPortError::Rejected)
    );
    Ok(())
}

#[test]
fn header_and_context_menu_origins_are_guarded() -> TestResult {
    for header in [true, false] {
        check_origin(header)?;
    }
    Ok(())
}

fn check_origin(header: bool) -> TestResult {
    let mut case = Case::new()?;
    let (operation, origin) = case.origin_operation(header);
    case.forward_from(1, operation, origin)
        .map_err(|error| format!("proposal: {error:?}"))?;
    let original = case.owner.borrow().view().groups.groups().to_vec();
    case.owner
        .borrow_mut()
        .apply_group_lifecycle(GroupLifecycleAction::Ungroup { id: "g".into() })?
        .binding_epoch?;
    case.owner.borrow_mut().context.groups = TextTabGroups::new(original.clone());
    assert!(matches!(
        case.owner.borrow_mut().apply_pending_group_popup_action(),
        Err(crate::GroupPopupApplyError::ProjectionChanged)
    ));
    assert_eq!(case.owner.borrow().view().groups.groups(), original);
    Ok(())
}
