use super::{
    TestResult,
    fixture::{A_SLOT, Fixture},
    root::shift_left,
    root_actions::save,
    stale::Capture,
};
use egui::Event;
use kle_storybook_host::{ClipboardError, HostError, StorageError, WorkspaceEffectOutcome};

#[test]
fn d2_clipboard_io_rejection_is_not_workspace_applied_or_old_host_notice() -> TestResult {
    let mut fixture = Fixture::new(false)?;
    let mut root = fixture.session()?;
    root.focus()?;
    root.send(shift_left())?;
    let expected = HostError::Clipboard(ClipboardError::Unconfigured);
    let capture = Capture::new(&fixture)?;
    let log = fixture.provider.effect_log()?;
    log.drain();
    assert_eq!(root.send(vec![Event::Copy])?, 1);
    assert!(matches!(
        log.take(),
        Some(WorkspaceEffectOutcome::OperationRejected(
            HostError::Clipboard(ClipboardError::Unconfigured)
        ))
    ));
    assert!(log.take().is_none());
    capture.current_a_rejected(&fixture, &expected)
}

#[test]
fn d2_real_storage_rejection_is_not_workspace_applied() -> TestResult {
    let mut fixture = Fixture::new(false)?;
    let mut root = fixture.session()?;
    root.focus()?;
    root.send(vec![Event::Text("x".into())])?;
    root.synchronize(&mut fixture.provider)?;
    root.focus()?;
    std::fs::write(&fixture.paths[A_SLOT], "external replacement")?;
    let canonical = std::fs::canonicalize(&fixture.paths[A_SLOT])?;
    let expected = HostError::Storage(StorageError::ExternalChange {
        path: canonical.clone(),
    });
    let capture = Capture::new(&fixture)?;
    let log = fixture.provider.effect_log()?;
    log.drain();
    save(&mut root)?;
    let rejected: Vec<_> = log
        .drain()
        .into_iter()
        .filter(|outcome| !matches!(outcome, WorkspaceEffectOutcome::Applied))
        .collect();
    assert!(matches!(
        rejected.as_slice(),
        [WorkspaceEffectOutcome::OperationRejected(
            HostError::Storage(StorageError::ExternalChange { path })
        )] if path == &canonical
    ));
    capture.current_a_rejected(&fixture, &expected)
}
