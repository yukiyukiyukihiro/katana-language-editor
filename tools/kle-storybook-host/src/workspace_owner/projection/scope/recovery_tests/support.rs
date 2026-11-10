use super::*;

pub(super) fn text(events: Vec<TextSurfaceEvent>) -> EventBatch {
    EventBatch {
        text: events,
        search: Vec::new(),
        toolbar: Vec::new(),
    }
}

pub(super) fn gutter(logical_row: usize) -> TextSurfaceEvent {
    TextSurfaceEvent::GutterRowActivated { logical_row }
}

pub(super) fn ack(token: TextSurfaceScrollRequestToken) -> TextSurfaceEvent {
    TextSurfaceEvent::ScrollRequestAcknowledged(TextSurfaceScrollRequestAcknowledgement {
        token,
        target_bounds: None,
        scroll_x: 0,
        scroll_y: 0,
    })
}

pub(super) fn pending(case: &NoticeCase) -> TestResult<TextSurfaceScrollRequest> {
    case.host
        .shared()
        .borrow()
        .search_navigation
        .pending()
        .ok_or("missing pending".into())
}

pub(super) fn current(case: &NoticeCase) -> TestResult<WorkspaceEffectScope> {
    let mut owner = case.owner.try_borrow_mut()?;
    let projection = owner.allocate_workspace_projection()?;
    let scope = WorkspaceEffectScope::new(
        &case.owner,
        owner.binding_stamp()?,
        projection,
        case.log.clone(),
    );
    scope.prepare_current(&owner)?;
    Ok(scope)
}

pub(super) fn dispatch(
    case: &NoticeCase,
    scope: &WorkspaceEffectScope,
    batch: EventBatch,
) -> TestResult {
    let delivery = case
        .host
        .shared()
        .borrow()
        .search_navigation
        .delivery_view();
    scope
        .effect_with_delivery(case.host.state().revision, batch, &delivery)
        .consume_once()
        .map_err(|e| format!("{e:?}"))?;
    Ok(())
}

pub(super) fn stale_ack(
    case: &NoticeCase,
) -> TestResult<(KucOpaqueHostEffectBatch, TextSurfaceScrollRequestToken)> {
    let first = current(case)?;
    dispatch(case, &first, text(vec![gutter(0)]))?;
    let scope = current(case)?;
    let delivery = case
        .host
        .shared()
        .borrow()
        .search_navigation
        .delivery_view();
    let token = pending(case)?.token;
    let ack =
        TextSurfaceEvent::ScrollRequestAcknowledged(TextSurfaceScrollRequestAcknowledgement {
            token: token.clone(),
            target_bounds: None,
            scroll_x: 0,
            scroll_y: 0,
        });
    let effect = scope.effect_with_delivery(case.host.state().revision, text(vec![ack]), &delivery);
    current(case)?;
    case.log.drain();
    Ok((effect, token))
}

pub(super) fn select(case: &NoticeCase, path: &std::path::Path) -> TestResult {
    case.owner
        .try_borrow_mut()?
        .select_document(path, crate::SelectionIntent::Foreground)?
        .binding_epoch?;
    Ok(())
}

pub(super) fn assert_no_pending_terminal(case: &NoticeCase) -> TestResult {
    case.host
        .shared()
        .borrow()
        .search_navigation
        .assert_no_pending_terminal();
    Ok(())
}

pub(super) fn assert_old_projection_rejected(case: &NoticeCase) -> TestResult {
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::OldProjection
        ))
    ));
    Ok(())
}
