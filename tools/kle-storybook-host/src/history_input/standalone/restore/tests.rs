use crate::{FunctionalEditorHost, test_support::HistoryFaultFixture};

#[test]
fn history_fault_fixture_prepares_and_reads_the_fixed_terminal_counter()
-> Result<(), crate::HostError> {
    let host = FunctionalEditorHost::with_document("seed", false)?;
    let fixture = HistoryFaultFixture::prepare_terminal_rollback_overflow(&host)?;
    assert_eq!(fixture.latest_projection_revision()?, u64::MAX - 2);
    Ok(())
}
