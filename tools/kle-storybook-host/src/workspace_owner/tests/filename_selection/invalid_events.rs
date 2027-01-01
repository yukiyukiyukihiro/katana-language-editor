use super::super::filename_selection::{event, first_row_target, selection};
use super::super::{TestResult, fixture::Fixture, snapshot::OwnerSnapshot};
use crate::WorkspaceFilenameSelectionError;
use katana_ui_core::egui::text_command_surface::{KucDialogTarget, SelectionDialogOperation};

#[test]
fn invalid_revision_mode_target_and_operation_leave_owner_and_disk_unchanged() -> TestResult {
    for invalid in 0..4 {
        let mut fixture = Fixture::new(Some(0), false)?;
        let selection = selection(fixture.paths[0].clone())?;
        let event = invalid_event(invalid);
        let before = OwnerSnapshot::capture(&fixture)?;
        assert!(matches!(
            fixture.owner.select_filename_result(&selection, &event),
            Err(WorkspaceFilenameSelectionError::Selection(_))
        ));
        before.unchanged(&fixture)?;
    }
    Ok(())
}

fn invalid_event(
    invalid: usize,
) -> katana_ui_core::egui::text_command_surface::SelectionDialogEvent {
    let mut event = event(first_row_target());
    match invalid {
        0 => event.revision -= 1,
        1 => replace_mode(&mut event),
        2 => replace_target(&mut event),
        _ => event.operation = SelectionDialogOperation::Cancelled,
    }
    event
}

fn replace_mode(event: &mut katana_ui_core::egui::text_command_surface::SelectionDialogEvent) {
    if let SelectionDialogOperation::ResultSelected { mode, .. } = &mut event.operation {
        *mode = KucDialogTarget::from_opaque_bytes(b"other");
    }
}

fn replace_target(event: &mut katana_ui_core::egui::text_command_surface::SelectionDialogEvent) {
    if let SelectionDialogOperation::ResultSelected { target, .. } = &mut event.operation {
        *target = KucDialogTarget::from_opaque_bytes(b"unknown target");
    }
}
