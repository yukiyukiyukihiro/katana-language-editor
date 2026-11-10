use super::WorkspaceEffectScope;
use crate::{WorkspaceDialogOutcome, WorkspaceEffectOutcome, WorkspaceRejection};
use katana_ui_core::egui::text_command_surface::SelectionDialogOperation;
use support::{Case, TestResult, empty, event};

mod staging;
mod support;

#[test]
fn ignores_a_displayed_dialog_after_the_owner_has_closed_it() -> TestResult {
    let case = Case::new(None)?;
    let scope = case.scope()?;
    case.owner
        .borrow_mut()
        .set_search_modal_open(false)?
        .binding_epoch?;
    scope
        .effect_with_dialog(
            0,
            empty(),
            vec![event(SelectionDialogOperation::Closed)],
            None,
        )
        .consume_once()
        .map_err(|error| format!("{error:?}"))?;
    assert!(matches!(
        case.provider.effect_log()?.drain().as_slice(),
        [WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::DialogClosed
        )]
    ));
    case.assert_no_dialog_outcomes()?;
    Ok(())
}

#[test]
fn closes_a_global_modal_without_an_active_text_document() -> TestResult {
    let case = Case::new(None)?;
    case.scope()?
        .effect_with_dialog(
            0,
            empty(),
            vec![event(SelectionDialogOperation::Closed)],
            None,
        )
        .consume_once()
        .map_err(|error| format!("{error:?}"))?;
    assert!(!case.owner.borrow().view().search_modal_open);
    assert!(matches!(
        case.provider
            .search_dialog_log()
            .ok_or("dialog log")?
            .drain()
            .as_slice(),
        [WorkspaceDialogOutcome::Closed]
    ));
    assert!(matches!(
        case.provider.effect_log()?.drain().as_slice(),
        [WorkspaceEffectOutcome::Applied]
    ));
    Ok(())
}

#[test]
fn rejects_an_old_root_projection_without_closing_the_current_modal() -> TestResult {
    let case = Case::new(None)?;
    let scope = case.scope()?;
    let _lease = case.provider.issue()?;
    scope
        .effect_with_dialog(
            0,
            empty(),
            vec![event(SelectionDialogOperation::Closed)],
            None,
        )
        .consume_once()
        .map_err(|error| format!("{error:?}"))?;
    assert!(case.owner.borrow().view().search_modal_open);
    assert!(matches!(
        case.provider.effect_log()?.drain().as_slice(),
        [WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::OldProjection
        )]
    ));
    Ok(())
}

#[test]
fn rejects_a_foreign_owner_stamp_even_when_both_active_bindings_are_empty() -> TestResult {
    let case = Case::new(None)?;
    let foreign = Case::new(None)?;
    let owner = case.owner.borrow();
    let scope = WorkspaceEffectScope::new(
        &case.owner,
        foreign.owner.borrow().binding_stamp()?,
        owner.projection.revision,
        case.provider.effect_log()?,
    )
    .with_dialog(case.provider.dialog.clone());
    drop(owner);
    scope
        .effect_with_dialog(
            0,
            empty(),
            vec![event(SelectionDialogOperation::Closed)],
            None,
        )
        .consume_once()
        .map_err(|error| format!("{error:?}"))?;
    assert!(case.owner.borrow().view().search_modal_open);
    assert!(matches!(
        case.provider.effect_log()?.drain().as_slice(),
        [WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::BindingChanged
        )]
    ));
    Ok(())
}

#[test]
fn malformed_dialog_tail_is_rejected_before_the_document_selection_changes() -> TestResult {
    let case = Case::new(Some(0))?;
    let host = case.host()?;
    let before = host.state();
    let mut batch = empty();
    batch.text.push(
        katana_ui_core::text_surface::TextSurfaceEvent::SelectionChanged {
            selection_start: 1,
            selection_end: 2,
        },
    );
    let events = malformed_events();
    assert!(
        case.scope()?
            .effect_with_dialog(before.revision, batch, events, None)
            .consume_once()
            .is_err()
    );
    assert_eq!(host.state(), before);
    assert!(case.owner.borrow().view().search_modal_open);
    assert!(
        case.provider
            .search_dialog_log()
            .ok_or("dialog log")?
            .drain()
            .is_empty()
    );
    Ok(())
}

fn malformed_events() -> Vec<katana_ui_core::egui::text_command_surface::SelectionDialogEvent> {
    vec![
        event(SelectionDialogOperation::Closed),
        event(SelectionDialogOperation::Failed {
            message: "bad tail".into(),
        }),
    ]
}
