use super::{FileFixture, HostError, StorageError, apply, selected_file_host};
use std::error::Error;

#[test]
fn save_then_edit_records_save_point_without_clearing_later_dirty() -> Result<(), Box<dyn Error>> {
    let fixture = FileFixture::new("text")?;
    let host = selected_file_host(&fixture, false)?;
    apply(&host, vec!["bold"])?;
    apply(&host, vec!["save", "bold"])?;
    assert_eq!(fixture.read()?, "**text**");
    assert_eq!(host.state().text, "****text****");
    assert_eq!(host.state().revision, 3);
    assert!(host.state().dirty);
    let shared = host.shared();
    let state = shared.borrow();
    assert_eq!(state.saved_revision, 2);
    assert_eq!(state.pending_save_revision, None);
    Ok(())
}

#[test]
fn final_save_in_batch_commits_the_last_revision() -> Result<(), Box<dyn Error>> {
    let fixture = FileFixture::new("text")?;
    let host = selected_file_host(&fixture, false)?;
    apply(&host, vec!["bold"])?;
    apply(&host, vec!["save", "bold", "save"])?;
    assert_eq!(fixture.read()?, "****text****");
    assert_eq!(host.state().text, "****text****");
    assert_eq!(host.state().revision, 3);
    assert!(!host.state().dirty);
    let shared = host.shared();
    let state = shared.borrow();
    assert_eq!(state.saved_revision, 3);
    assert_eq!(state.pending_save_revision, None);
    Ok(())
}

#[test]
fn failed_save_does_not_commit_a_pending_saved_revision() -> Result<(), Box<dyn Error>> {
    let fixture = FileFixture::new("text")?;
    let host = selected_file_host(&fixture, false)?;
    apply(&host, vec!["bold"])?;
    fixture.write("external")?;
    let before = host.state();
    assert!(matches!(
        apply(&host, vec!["save"]),
        Err(HostError::Storage(StorageError::ExternalChange { .. }))
    ));
    assert_eq!(host.state(), before);
    let shared = host.shared();
    let state = shared.borrow();
    assert_eq!(state.saved_revision, 1);
    assert_eq!(state.pending_save_revision, None);
    assert_eq!(fixture.read()?, "external");
    Ok(())
}
