use super::checks::{assert_old_port_still_delivers, assert_save_committed};
use super::helpers::{
    apply_workspace, capture_delivery_port, query_and_save_batch, workspace_fixture,
};

#[test]
fn successful_save_commits_session_and_retains_old_delivery_journal() -> super::helpers::TestResult
{
    let mut fixture = workspace_fixture()?;
    let (old_port, old_token) = capture_delivery_port(&fixture)?;
    apply_workspace(&fixture.host, &mut fixture.session, query_and_save_batch())?;
    assert_save_committed(&fixture)?;
    assert_old_port_still_delivers(&fixture, old_port, old_token);
    Ok(())
}
