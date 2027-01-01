use super::fixture::provider_with_fixture;
use super::*;
use crate::search_navigation::{ScrollBinding, delivery::ProjectionDelivery};
use katana_ui_core::text_surface::{
    TextSurfaceEvent, TextSurfaceScrollRequestAcknowledgement, TextSurfaceScrollRequestToken,
};

fn issue_request(
    provider: &mut WorkspaceLeaseProvider,
    host: &crate::FunctionalEditorHost,
) -> TestResult<ProjectionDelivery> {
    let _lease = provider
        .retain_lease()
        .map_err(|error| format!("{error:?}"))?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    let edit_revision = state.snapshot.revision();
    let projection_revision = state.latest_projection_revision;
    state
        .search_navigation
        .activate_gutter(1, edit_revision, projection_revision)?;
    Ok(state.search_navigation.delivery_view())
}

fn assert_journal_contains_rejected_attempt(
    provider: &WorkspaceLeaseProvider,
    host: &crate::FunctionalEditorHost,
) -> TestResult {
    let binding = provider.owner.try_borrow()?.binding_stamp()?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    let records = state
        .search_navigation
        .plan_recovery(ScrollBinding::Workspace(binding));
    assert_eq!(records.len(), 1);
    Ok(())
}

fn acknowledgement(token: TextSurfaceScrollRequestToken) -> TextSurfaceEvent {
    TextSurfaceEvent::ScrollRequestAcknowledged(TextSurfaceScrollRequestAcknowledgement {
        token,
        target_bounds: None,
        scroll_x: 0,
        scroll_y: 0,
    })
}

fn staged_ack(
    provider: &mut WorkspaceLeaseProvider,
    host: &crate::FunctionalEditorHost,
    delivery: &ProjectionDelivery,
) -> Result<KucOpaqueHostEffectBatch, Box<dyn Error>> {
    let owner = provider.owner.try_borrow()?;
    let stamp = owner.binding_stamp()?;
    let scope = provider
        .effect_scope(&owner, &stamp, owner.projection.revision)
        .with_staging(provider.staging.capture()?);
    let token = host
        .shared()
        .borrow()
        .search_navigation
        .pending()
        .ok_or("missing issued request")?
        .token;
    let batch = EventBatch {
        text: vec![acknowledgement(token)],
        toolbar: Vec::new(),
        search: Vec::new(),
    };
    Ok(scope.effect_with_delivery(host.state().revision, batch, delivery))
}

#[test]
fn discarded_queue_rejects_real_delivery_attempt_into_journal() -> TestResult {
    let parts = provider_with_fixture()?;
    let (host, mut provider) = (parts.host, parts.provider);
    let delivery = issue_request(&mut provider, &host)?;
    let log = provider.effect_log()?;
    let staged = provider.begin_staged_document_frame()?;
    staged_ack(&mut provider, &host, &delivery)?
        .consume_once()
        .map_err(|error| format!("{error:?}"))?;
    staged.discard();
    assert!(matches!(
        log.take(),
        Some(WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::StagedFrameClosed
        ))
    ));
    assert_journal_contains_rejected_attempt(&provider, &host)?;
    Ok(())
}

#[test]
fn dropping_extracted_pending_rejects_real_delivery_attempt_into_journal() -> TestResult {
    let parts = provider_with_fixture()?;
    let (host, mut provider) = (parts.host, parts.provider);
    let before = host.state();
    let delivery = issue_request(&mut provider, &host)?;
    let log = provider.effect_log()?;
    let staged = provider.begin_staged_document_frame()?;
    staged_ack(&mut provider, &host, &delivery)?
        .consume_once()
        .map_err(|error| format!("{error:?}"))?;
    let pending = staged.take()?.pop().ok_or("missing staged effect")?;
    drop(staged);
    assert_rejected_attempt_logged(&log);
    assert_journal_contains_rejected_attempt(&provider, &host)?;
    assert_eq!(host.state(), before);
    drop(pending);
    assert_journal_contains_rejected_attempt(&provider, &host)?;
    assert!(log.take().is_none());
    assert_eq!(host.state(), before);
    Ok(())
}

fn assert_rejected_attempt_logged(log: &crate::WorkspaceEffectLog) {
    assert!(matches!(
        log.take(),
        Some(WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::StagedFrameClosed
        ))
    ));
}
