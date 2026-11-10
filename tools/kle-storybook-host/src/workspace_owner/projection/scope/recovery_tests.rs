use super::super::WorkspaceEffectScope;
use super::notice_fixture::NoticeCase;
use super::replacement::TestResult;
use crate::effects::HostEffectApplier;
use crate::{HostError, WorkspaceEffectOutcome, WorkspaceRejection, event_batch::EventBatch};
use katana_ui_core::{egui::text_command_surface::KucOpaqueHostEffectBatch, text_surface::*};

#[path = "recovery_tests/public_root.rs"]
mod public_root;
#[path = "recovery_tests/support.rs"]
mod support;
use support::{current, dispatch, gutter, pending, stale_ack, text};

#[test]
fn rejected_ack_changes_only_delivery_journal_then_current_guard_abandons_it() -> TestResult {
    let case = NoticeCase::new(false)?;
    let (effect, token) = stale_ack(&case)?;
    let before = case.host.state();
    let request = pending(&case)?;
    let bytes = case.read()?;
    effect.consume_once().map_err(|e| format!("{e:?}"))?;
    assert_eq!(case.host.state(), before);
    assert_eq!(pending(&case)?, request);
    assert_eq!(case.read()?, bytes);
    assert_eq!(
        case.host.last_effect_error().as_deref(),
        Some("existing notice")
    );
    assert_eq!(request.token, token);
    current(&case)?;
    support::assert_no_pending_terminal(&case)?;
    support::assert_old_projection_rejected(&case)?;
    Ok(())
}

#[test]
fn superseded_intent_is_not_cleared_by_an_old_response_record() -> TestResult {
    let case = NoticeCase::new(false)?;
    let (effect, _) = stale_ack(&case)?;
    effect.consume_once().map_err(|e| format!("{e:?}"))?;
    let shared = case.host.shared();
    let mut state = shared.borrow_mut();
    let edit = state.snapshot.revision();
    let projection = state.latest_projection_revision;
    state
        .search_navigation
        .activate_gutter(1, edit, projection)?;
    let new_request = state.search_navigation.pending();
    drop(state);
    current(&case)?;
    assert_eq!(shared.borrow().search_navigation.pending(), new_request);
    Ok(())
}

#[test]
fn reentering_same_host_invalidates_only_its_old_binding_pending() -> TestResult {
    let case = NoticeCase::new(false)?;
    let scope = current(&case)?;
    dispatch(&case, &scope, text(vec![gutter(0)]))?;
    let old = pending(&case)?;
    let other = case.directory.path().join("b.md");
    std::fs::write(&other, "other")?;
    support::select(&case, &other)?;
    support::select(&case, &case.directory.path().join("a.md"))?;
    assert_eq!(pending(&case)?, old);
    let before = case.host.state();
    current(&case)?;
    assert_eq!(case.host.state(), before);
    support::assert_no_pending_terminal(&case)?;
    let scope = current(&case)?;
    dispatch(&case, &scope, text(vec![gutter(0)]))?;
    let retried = pending(&case)?;
    assert_ne!(retried.token, old.token);
    Ok(())
}

#[test]
fn failed_current_batch_does_not_commit_recovery_or_consume_its_record() -> TestResult {
    let case = NoticeCase::new(false)?;
    let (effect, _) = stale_ack(&case)?;
    effect.consume_once().map_err(|e| format!("{e:?}"))?;
    let request = pending(&case)?;
    let shared = case.host.shared();
    let state = shared.borrow();
    let revision = state.snapshot.revision();
    let projection = state.latest_projection_revision;
    drop(state);
    let mut batch = text(Vec::new());
    batch
        .toolbar
        .push(super::notice_batches::command("unknown").toolbar.remove(0));
    let result = HostEffectApplier::apply_batch(&shared, revision, projection, batch);
    assert!(matches!(result, Err(HostError::UnsupportedEvent)));
    assert_eq!(pending(&case)?, request);
    current(&case)?;
    case.host
        .shared()
        .borrow()
        .search_navigation
        .assert_no_pending_terminal();
    Ok(())
}

#[test]
fn owner_borrow_fault_records_response_without_changing_pending() -> TestResult {
    let case = NoticeCase::new(false)?;
    let scope = current(&case)?;
    dispatch(&case, &scope, text(vec![gutter(0)]))?;
    let delivery = case
        .host
        .shared()
        .borrow()
        .search_navigation
        .delivery_view();
    let request = pending(&case)?;
    let ack = support::ack(request.token.clone());
    let effect = scope.effect_with_delivery(case.host.state().revision, text(vec![ack]), &delivery);
    let borrowed = case.owner.try_borrow_mut()?;
    assert!(effect.consume_once().is_err());
    assert_eq!(pending(&case)?, request);
    drop(borrowed);
    current(&case)?;
    case.host
        .shared()
        .borrow()
        .search_navigation
        .assert_no_pending_terminal();
    Ok(())
}
