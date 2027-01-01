use super::*;

#[test]
fn component_pinned_trailing_control_is_strip() -> TestResult {
    let mut case = fixture::case_with_setup(Some(0), false, |owner| {
        owner.toggle_pin(0)?;
        Ok(())
    })?;
    send(
        &mut case,
        1,
        TabStripProposalOperation::SelectNext,
        Origin::Navigation,
    )?;
    let unpin = TabStripProposalOperation::SetPinned {
        tab: case.tabs[0].clone(),
        pinned: false,
    };
    send(&mut case, 2, unpin, Origin::TrailingControl)?;
    assert!(case.owner.borrow().pending_tab_selection().is_some());
    assert!(matches!(
        case.log.drain().as_slice(),
        [
            WorkspaceTabOutcome::SelectionQueued(_),
            WorkspaceTabOutcome::Unchanged
        ]
    ));
    Ok(())
}

#[test]
fn component_legacy_no_origin_keeps_strip_order() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let close = TabStripProposalOperation::RequestClose(case.tabs[2].clone());
    case.accepted(1, close)?;
    let select = TabStripProposalOperation::SelectTab(case.tabs[1].clone());
    case.accepted(2, select)?;
    assert_eq!(
        case.owner.borrow().pending_tab_selection(),
        Some(case.files[1].as_path())
    );
    case.advance_workspace_update()?;
    assert_eq!(case.owner.borrow().view().raw_active_index, Some(1));
    Ok(())
}

#[test]
fn component_update_consumes_phase_and_next_update_is_independent() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let close = TabStripProposalOperation::RequestClose(case.tabs[2].clone());
    send(&mut case, 1, close, Origin::TrailingControl)?;
    case.advance_workspace_update()?;
    assert!(case.owner.borrow().pending_tab_action.phase.is_none());
    case.owner
        .borrow_mut()
        .queue_tab_selection(case.files[1].clone());
    case.advance_workspace_update()?;
    assert_eq!(case.owner.borrow().view().raw_active_index, Some(1));
    assert!(case.owner.borrow().pending_tab_action.phase.is_none());
    Ok(())
}

#[test]
fn component_failed_save_retains_original_typed_report() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let root = case.files[0].parent().ok_or("fixture root missing")?;
    let failed = root.join("failed-settings");
    std::fs::create_dir(&failed)?;
    case.owner.borrow_mut().context.store =
        crate::AppGroupStore::new(failed, root.join("global.json"));
    let ungroup = TabStripProposalOperation::Ungroup(case.groups[0].clone());
    send(&mut case, 1, ungroup, Origin::GroupPopup)?;
    case.advance_workspace_update()?;
    assert_failed_report(&case)
}

fn assert_failed_report(case: &Case) -> TestResult {
    match case.log.drain().as_slice() {
        [
            WorkspaceTabOutcome::GroupQueued(_),
            WorkspaceTabOutcome::Group(operation),
        ] => {
            let report = operation
                .outcome
                .as_ref()
                .map_err(|error| error.to_string())?;
            assert!(
                report
                    .attempts
                    .iter()
                    .any(|attempt| attempt.stage == crate::SaveStage::SettingsWrite
                        && matches!(&attempt.outcome, crate::SaveOutcome::Failed(_)))
            );
            Ok(())
        }
        _ => Err("typed failed save report missing".into()),
    }
}

#[test]
fn component_drag_terminal_reorder_classifies_without_offering_drag() -> TestResult {
    use crate::workspace_owner::pending_tab_action::TabActionPhase;
    use katana_ui_core::egui::text_command_surface::TabStripTabPlacement;
    let case = Case::new(Some(0), false)?;
    let operation = TabStripProposalOperation::ReorderTab {
        source: case.tabs[0].clone(),
        destination: TabStripTabPlacement::EndOfStrip,
    };
    assert!(matches!(
        super::super::super::arbitration::phase(&operation, Some(Origin::DragTerminal)),
        TabActionPhase::Drag
    ));
    Ok(())
}

#[test]
fn component_unchanged_navigation_keeps_previous_close() -> TestResult {
    let mut case = Case::new(None, false)?;
    let close = TabStripProposalOperation::RequestClose(case.tabs[2].clone());
    send(&mut case, 1, close, Origin::TrailingControl)?;
    send(
        &mut case,
        2,
        TabStripProposalOperation::SelectNext,
        Origin::Navigation,
    )?;
    assert!(case.owner.borrow().pending_tab_close_identity().is_some());
    assert!(matches!(
        case.log.drain().as_slice(),
        [
            WorkspaceTabOutcome::CloseQueued(_),
            WorkspaceTabOutcome::Unchanged
        ]
    ));
    Ok(())
}
