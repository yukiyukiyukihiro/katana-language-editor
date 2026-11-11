use super::*;
use katana_language_editor::editing::ByteSelection;
use kle_storybook_host::{WorkspaceEffectOutcome, WorkspaceRejection};

#[path = "staged_document/fixture.rs"]
mod fixture;
use fixture::Fixture;

#[path = "staged_document/discarded_pass.rs"]
mod discarded_pass;

const REPLACEMENT: &str = "入力日本語⭐️";

#[test]
fn real_root_text_is_inert_until_taken_and_consumed() -> TestResult {
    let mut fixture = Fixture::new()?;
    let before = fixture.state()?;
    let log = fixture.provider.effect_log()?;
    let staged = fixture.provider.begin_staged_document_frame()?;
    fixture.type_text(REPLACEMENT)?;
    assert_eq!(fixture.state()?, before);
    fixture.original_disk()?;
    assert!(log.take().is_none());
    let mut pending = staged.take()?;
    assert_eq!(
        pending.len(),
        1,
        "real root must issue exactly one document effect"
    );
    pending
        .pop()
        .ok_or("missing actual document effect")?
        .consume()
        .map_err(fixture::error)?;
    assert!(matches!(log.take(), Some(WorkspaceEffectOutcome::Applied)));
    assert!(log.take().is_none());
    verify_changed(&fixture, &before)?;
    fixture.original_disk()?;
    Ok(())
}

fn verify_changed(fixture: &Fixture, before: &kle_storybook_host::DocumentState) -> TestResult {
    let after = fixture.state()?;
    assert_eq!(after.text, REPLACEMENT);
    assert_eq!(
        after.selection,
        ByteSelection::new(REPLACEMENT.len(), REPLACEMENT.len())
    );
    assert_eq!(after.revision, before.revision + 1);
    assert_eq!(after.undo_len, before.undo_len + 1);
    assert_eq!(after.redo_len, 0);
    assert_eq!(after.read_only, before.read_only);
    assert!(after.dirty);
    Ok(())
}

#[test]
fn discarding_real_input_preserves_body_and_default_immediate_route() -> TestResult {
    let mut fixture = Fixture::new()?;
    let before = fixture.state()?;
    let log = fixture.provider.effect_log()?;
    let staged = fixture.provider.begin_staged_document_frame()?;
    fixture.type_text(REPLACEMENT)?;
    staged.discard();
    assert!(matches!(
        log.take(),
        Some(WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::StagedFrameClosed
        ))
    ));
    assert!(log.take().is_none());
    assert_eq!(fixture.state()?, before);
    fixture.original_disk()?;
    fixture.select_all()?;
    log.drain();
    fixture.type_text(REPLACEMENT)?;
    verify_changed(&fixture, &before)?;
    fixture.original_disk()?;
    Ok(())
}
