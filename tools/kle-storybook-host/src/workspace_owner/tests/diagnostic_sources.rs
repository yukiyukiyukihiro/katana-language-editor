use super::{TestResult, fixture::Fixture, snapshot::OwnerSnapshot};
use crate::{HostError, SelectionIntent, WorkspaceCloseOutcome, WorkspaceDiagnosticSource};
use std::fs;

#[test]
fn diagnostic_sources_keep_order_and_content_without_mutation() -> TestResult {
    let fixture = mixed_fixture()?;
    let loaded_text = loaded_text(&fixture)?;
    fs::write(&fixture.paths[0], "overwritten on disk\n")?;
    let before = OwnerSnapshot::capture(&fixture)?;

    let actual = fixture.owner.diagnostic_sources()?;

    assert_sources(&fixture, actual, loaded_text);
    before.unchanged(&fixture)
}

#[test]
fn diagnostic_sources_exclude_the_closed_document() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let before = fixture.owner.diagnostic_sources()?;
    assert_eq!(
        before.iter().map(|s| &s.path).collect::<Vec<_>>(),
        [&fixture.paths[0], &fixture.paths[2]]
    );
    let close = fixture.owner.request_close_document(0)?;
    close.binding_epoch?;
    assert_eq!(
        close.outcome.outcome,
        WorkspaceCloseOutcome::Closed {
            path: Some(fixture.paths[0].clone())
        }
    );
    close
        .outcome
        .persistence
        .ok_or("close did not attempt persistence")??;
    assert_eq!(fixture.owner.diagnostic_sources()?, before[1..]);
    Ok(())
}

#[test]
fn diagnostic_sources_report_a_live_buffer_borrow_conflict() -> TestResult {
    let fixture = Fixture::new(Some(0), false)?;
    let host = fixture
        .owner
        .coordinator
        .active_host()
        .ok_or("active loaded host")?;
    let state = host.shared();
    let _held = state.borrow_mut();
    assert!(matches!(
        fixture.owner.diagnostic_sources(),
        Err(HostError::StateBorrowConflict)
    ));
    Ok(())
}

fn mixed_fixture() -> TestResult<Fixture> {
    let mut fixture = Fixture::new(Some(0), true)?;
    let markdown = fixture.directory.path().join("background.Markdown");
    let text = fixture.directory.path().join("background.txt");
    fs::write(&markdown, "from disk markdown\n")?;
    fs::write(&text, "not a diagnostic source\n")?;
    fixture
        .owner
        .select_document(&markdown, SelectionIntent::Background)?
        .binding_epoch?;
    fixture
        .owner
        .select_document(&text, SelectionIntent::Background)?
        .binding_epoch?;
    Ok(fixture)
}

fn loaded_text(fixture: &Fixture) -> TestResult<String> {
    Ok(fixture
        .owner
        .coordinator
        .active_host()
        .ok_or("active loaded host")?
        .shared()
        .borrow()
        .snapshot
        .text()
        .to_owned())
}

fn assert_sources(fixture: &Fixture, actual: Vec<WorkspaceDiagnosticSource>, loaded: String) {
    let markdown = fixture.directory.path().join("background.Markdown");
    assert_eq!(
        actual,
        vec![
            WorkspaceDiagnosticSource {
                path: fixture.paths[0].clone(),
                text: loaded
            },
            WorkspaceDiagnosticSource {
                path: fixture.paths[2].clone(),
                text: "file 2\n".into()
            },
            WorkspaceDiagnosticSource {
                path: markdown,
                text: "from disk markdown\n".into()
            },
        ]
    );
}
