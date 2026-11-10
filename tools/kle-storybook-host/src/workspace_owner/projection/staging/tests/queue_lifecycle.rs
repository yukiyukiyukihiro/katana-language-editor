use super::assertions::{assert_frame_closed, assert_rejected_staged};
use super::fixture::provider_with_fixture;
use super::*;

#[test]
fn staged_effect_is_inert_until_taken_and_consumed() -> TestResult {
    let parts = provider_with_fixture()?;
    let (host, disk, mut provider) = (parts.host, parts.disk, parts.provider);
    let before = host.state();
    let log = provider.effect_log()?;
    let staged = provider.begin_staged_document_frame()?;
    effect(&mut provider)?
        .consume_once()
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(host.state(), before);
    for (path, bytes) in disk {
        assert_eq!(std::fs::read(path)?, bytes);
    }
    assert_eq!(host.last_effect_error().as_deref(), Some("existing notice"));
    assert!(log.take().is_none());
    let mut effects = staged.take()?;
    assert_eq!(effects.len(), 1);
    assert_frame_closed(&staged.take());
    effects
        .pop()
        .ok_or("missing effect")?
        .consume()
        .map_err(|e| format!("{e:?}"))?;
    assert!(matches!(log.take(), Some(WorkspaceEffectOutcome::Applied)));
    assert_ne!(host.state().selection, before.selection);
    Ok(())
}

#[test]
fn discard_rejects_pending_and_late_effects_and_duplicate_begin() -> TestResult {
    let parts = provider_with_fixture()?;
    let (host, mut provider) = (parts.host, parts.provider);
    let before = host.state();
    let log = provider.effect_log()?;
    let staged = provider.begin_staged_document_frame()?;
    assert!(matches!(
        provider.clone().begin_staged_document_frame(),
        Err(WorkspaceProjectionError::StagedFrameAlreadyOpen)
    ));
    let late = effect(&mut provider)?;
    effect(&mut provider)?
        .consume_once()
        .map_err(|e| format!("{e:?}"))?;
    staged.discard();
    assert_rejected_staged(&log);
    late.consume_once().map_err(|e| format!("{e:?}"))?;
    assert_rejected_staged(&log);
    assert_eq!(host.state(), before);
    assert!(provider.begin_staged_document_frame().is_ok());
    Ok(())
}
