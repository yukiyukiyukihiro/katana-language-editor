use super::fixture::{Fixture, TestResult};
use crate::HostError;
use std::fs;

#[test]
fn pending_history_restore_prevents_public_deadline_read_without_mutation() -> TestResult {
    let fixture = Fixture::observed_history()?;
    let pending = fixture.pending_candidate()?;
    *fixture.host.shared().borrow_mut() = pending;
    let before = fixture.host.state();
    let disk = fs::read(&fixture.path)?;
    let binding = fixture.host.history_binding(uuid::Uuid::new_v4());
    assert!(matches!(
        fixture.host.history_next_stable_observation_time(binding),
        Err(HostError::PendingHistoryRestore)
    ));
    assert_eq!(fixture.host.state(), before);
    assert_eq!(fs::read(&fixture.path)?, disk);
    Ok(())
}
