use super::support::{Case, Port, TestResult};
use crate::{WorkspaceTabOutcome, WorkspaceTabRejection};
use katana_ui_core::egui::text_command_surface::TabStripProposalPortError;
use std::path::PathBuf;

mod snapshot;
use snapshot::Snapshot;

#[test]
fn demo_prefix_alone_refuses_drag_without_mutating_owner_state() -> TestResult {
    for (path, pinned, allowed) in [
        (Some("Katana://Demo/document.md"), false, false),
        (Some("Katana://Demo/document.md"), true, false),
        (Some("Katana://Guide.md"), false, true),
        (Some("Katana://Demo"), false, true),
        (None, true, true),
    ] {
        run_case(path, pinned, allowed)?;
    }
    Ok(())
}

fn run_case(path: Option<&str>, pinned: bool, allowed: bool) -> TestResult {
    let mut case = Case::new()?;
    let path = match path {
        Some(path) => PathBuf::from(path),
        None => case._directory.path().join("pinned.md"),
    };
    let mut port = case.availability_port(&path, pinned)?;
    let snapshot = Snapshot::capture(&case)?;
    assert_start_and_cancel(&case, &mut port, allowed)?;
    if !allowed {
        snapshot.assert_refused_cut(&case);
    }
    snapshot.assert_unchanged(&case)
}

fn assert_start_and_cancel(case: &Case, port: &mut Port, allowed: bool) -> TestResult {
    let result = port.start_result(1);
    if allowed {
        assert_eq!(result, Ok(()));
        assert!(matches!(
            case.last(),
            Some(WorkspaceTabOutcome::DragStarted)
        ));
        port.cancel(2)?;
        assert!(matches!(
            case.last(),
            Some(WorkspaceTabOutcome::DragCancelled)
        ));
    } else {
        assert_eq!(result, Err(TabStripProposalPortError::Rejected));
        assert!(matches!(
            case.last(),
            Some(WorkspaceTabOutcome::Rejected(
                WorkspaceTabRejection::OperationNotOffered
            ))
        ));
    }
    Ok(())
}
