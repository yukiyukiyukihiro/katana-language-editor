use super::assertions::assert_rejected_staged;
use super::fixture::provider_with_fixture;
use super::*;
use std::rc::Rc;

#[test]
fn staged_effect_rejects_stale_projection() -> TestResult {
    let parts = provider_with_fixture()?;
    let (host, mut provider) = (parts.host, parts.provider);
    let before = host.state();
    let log = provider.effect_log()?;
    let staged = provider.begin_staged_document_frame()?;
    effect(&mut provider)?
        .consume_once()
        .map_err(|e| format!("{e:?}"))?;
    let pending = staged.take()?.pop().ok_or("missing effect")?;
    let _new_lease = provider.retain_lease().map_err(|e| format!("{e:?}"))?;
    pending.consume().map_err(|e| format!("{e:?}"))?;
    assert!(matches!(
        log.take(),
        Some(WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::OldProjection
        ))
    ));
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn staged_effect_rejects_owner_borrow() -> TestResult {
    let parts = provider_with_fixture()?;
    let (host, mut provider) = (parts.host, parts.provider);
    let owner = Rc::clone(&provider.owner);
    let before = host.state();
    let log = provider.effect_log()?;
    let staged = provider.begin_staged_document_frame()?;
    effect(&mut provider)?
        .consume_once()
        .map_err(|e| format!("{e:?}"))?;
    let pending = staged.take()?.pop().ok_or("missing effect")?;
    let borrowed = owner.borrow_mut();
    assert!(pending.consume().is_err());
    assert!(matches!(
        log.take(),
        Some(WorkspaceEffectOutcome::Fault(
            WorkspaceProjectionError::OwnerBorrow
        ))
    ));
    drop(borrowed);
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn taken_effect_rejects_after_frame_drop_and_registration_borrow_is_typed() -> TestResult {
    let parts = provider_with_fixture()?;
    let (host, mut provider) = (parts.host, parts.provider);
    let before = host.state();
    let log = provider.effect_log()?;
    let staged = provider.begin_staged_document_frame()?;
    effect(&mut provider)?
        .consume_once()
        .map_err(|e| format!("{e:?}"))?;
    let pending = staged.take()?.pop().ok_or("missing effect")?;
    drop(staged);
    pending.consume().map_err(|e| format!("{e:?}"))?;
    assert_rejected_staged(&log);
    assert_eq!(host.state(), before);
    let registration = provider.staging.clone();
    let _borrowed = registration.0.borrow_mut();
    assert!(matches!(
        provider.begin_staged_document_frame(),
        Err(WorkspaceProjectionError::StagedFrameBorrow)
    ));
    Ok(())
}
