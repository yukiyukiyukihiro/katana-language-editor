use super::{Fixture, TestResult, record_identity, request_for};
use crate::{ActiveDocumentView, DocumentSelectionOutcome, WorkspaceCloseOutcome};
use std::{fs, path::PathBuf};
use uuid::Uuid;

#[test]
fn confirmed_request_reselects_and_loads_the_unloaded_neighbor() -> TestResult {
    let (mut f, neighbor, neighbor_identity) = prepare_unloaded_neighbor()?;
    let request = request_for(&mut f, 0)?;
    let target_identity = record_identity(&f, &f.paths[0])?;
    assert_eq!(request.record_identity(), target_identity);

    let operation = f.owner.confirm_close_request(request)?;
    let report = operation.outcome?;
    operation.binding_epoch?;
    assert_eq!(
        report.outcome,
        WorkspaceCloseOutcome::Closed {
            path: Some(f.paths[0].clone())
        }
    );
    assert_eq!(record_identity(&f, &neighbor)?, neighbor_identity);
    let reselected = report.reselected_active.ok_or("reselection missing")?;
    assert!(matches!(
        reselected.outcome,
        DocumentSelectionOutcome::ReusedText
    ));
    assert!(matches!(
        f.owner.view().active,
        ActiveDocumentView::Text { path, state }
        if path == neighbor && state.text == "restored body\n" && !state.dirty
    ));
    assert_eq!(fs::read(&neighbor)?, b"restored body\n");
    Ok(())
}

fn prepare_unloaded_neighbor() -> TestResult<(Fixture, PathBuf, Uuid)> {
    let mut f = Fixture::new(Some(0), true)?;
    let neighbor = f.paths[1].clone();
    let identity = record_identity(&f, &neighbor)?;
    assert!(matches!(
        f.foreground(1)?,
        DocumentSelectionOutcome::RetainedUnloaded(_)
    ));
    fs::write(&neighbor, b"restored body\n")?;
    f.foreground(0)?;
    Ok((f, neighbor, identity))
}
