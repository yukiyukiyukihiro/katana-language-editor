use super::WorkspaceNavigationCoordinator;
use crate::Activation;
use std::fs;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn coordinator_system_constructor_uses_factory_for_new_hosts() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("coordinator.md");
    fs::write(&path, "text")?;
    let mut coordinator = WorkspaceNavigationCoordinator::new_with_system_clipboard();

    assert_eq!(
        coordinator.select_filename(&path, false)?,
        Activation::Opened
    );
    let host = coordinator.active_host().ok_or("active host")?;
    let mut clipboard = host.shared().borrow().clipboard.clone();
    assert!(clipboard.prepare_write("candidate".to_owned()).is_ok());
    assert!(matches!(clipboard.read_text(), Ok(text) if text == "candidate"));
    assert!(clipboard.backend_is_uninitialized());
    Ok(())
}
