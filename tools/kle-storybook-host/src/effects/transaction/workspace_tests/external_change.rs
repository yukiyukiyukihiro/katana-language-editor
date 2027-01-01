use super::checks::{assert_rejected_batch_is_atomic, retry_commits_recovery};
use super::helpers::workspace_fixture;

#[test]
fn external_change_rejects_batch_and_fresh_recovery_succeeds() -> super::helpers::TestResult {
    let mut fixture = workspace_fixture()?;
    std::fs::write(&fixture.path, "external change")?;
    assert_rejected_batch_is_atomic(&mut fixture)?;
    retry_commits_recovery(&mut fixture)
}
