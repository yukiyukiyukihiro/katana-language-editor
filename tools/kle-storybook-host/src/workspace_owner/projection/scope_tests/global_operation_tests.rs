use super::notice_fixture::{EDITED, INITIAL, NoticeCase, Snapshot};
use super::replacement::TestResult;
use crate::{
    WorkspaceEffectOutcome, WorkspaceGlobalOperation, WorkspaceLeaseProvider,
    WorkspaceProjectionError,
};
use std::rc::Rc;

#[path = "global_operation_tests/availability.rs"]
mod availability;
#[path = "global_operation_tests/borrows.rs"]
mod borrows;
#[path = "global_operation_tests/lifetime.rs"]
mod lifetime;
#[path = "global_operation_tests/same_projection.rs"]
mod same_projection;
#[path = "global_operation_tests/semantic_sequences.rs"]
mod semantic_sequences;
#[path = "global_operation_tests/virtual_paths.rs"]
mod virtual_paths;

#[test]
fn global_save_capture_has_no_side_effects() -> TestResult {
    let case = NoticeCase::dirty()?;
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    let before = Snapshot::capture(&case)?;
    assert!(
        provider
            .prepare_global_operation(WorkspaceGlobalOperation::Save)?
            .is_some()
    );
    assert!(!provider.activity.get());
    before.unchanged(&case)?;
    assert_eq!(case.read()?, INITIAL);
    Ok(())
}

#[test]
fn global_save_commits_captured_buffer_before_later_text_edit() -> TestResult {
    let case = NoticeCase::dirty()?;
    *case.host.effect_error_slot().try_borrow_mut()? = Some("prior save notice".into());
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    let text = same_projection::text_effect(&case, &provider, "later text")?;
    let save = provider
        .prepare_global_operation(WorkspaceGlobalOperation::Save)?
        .ok_or("save missing")?;
    super::notice_batches::consume(save)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Applied)
    ));
    assert_eq!(case.read()?, EDITED);
    assert!(!case.host.state().dirty);
    case.assert_notice(None);

    super::notice_batches::consume(text)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Applied)
    ));
    assert!(case.host.state().dirty);
    assert_eq!(case.read()?, EDITED);
    assert_eq!(case.host.state().text, "later text");
    Ok(())
}

#[test]
fn global_find_toggles_search_visibility() -> TestResult {
    let case = NoticeCase::new(false)?;
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    for visible in [true, false, true] {
        let effect = provider
            .prepare_global_operation(WorkspaceGlobalOperation::ToggleDocSearch)?
            .ok_or("Find operation missing")?;
        super::notice_batches::consume(effect)?;
        assert!(matches!(
            case.log.take(),
            Some(WorkspaceEffectOutcome::Applied)
        ));
        let shared = case.host.shared();
        assert_eq!(shared.try_borrow()?.search_visible, visible);
        case.assert_notice(Some("existing notice"));
    }
    Ok(())
}

#[test]
fn clean_global_save_preserves_existing_notice_and_real_file() -> TestResult {
    let case = NoticeCase::new(false)?;
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    let before = Snapshot::capture(&case)?;
    let save = provider
        .prepare_global_operation(WorkspaceGlobalOperation::Save)?
        .ok_or("Save effect missing")?;
    super::notice_batches::consume(save)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Applied)
    ));
    case.assert_notice(Some("existing notice"));
    before.unchanged(&case)
}

#[test]
fn global_save_with_stale_scope_does_not_write() -> TestResult {
    let case = NoticeCase::dirty()?;
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    let effect = provider
        .prepare_global_operation(WorkspaceGlobalOperation::Save)?
        .ok_or("save missing")?;
    case.dispatch(super::notice_batches::edit("newer buffer"))?;
    let before = Snapshot::capture(&case)?;
    super::notice_batches::consume(effect)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Rejected(_))
    ));
    before.unchanged(&case)
}

#[test]
fn global_operation_owner_borrow_failure_is_typed() -> TestResult {
    let case = NoticeCase::new(false)?;
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    let owner = case.owner.borrow_mut();
    assert!(matches!(
        provider.prepare_global_operation(WorkspaceGlobalOperation::Save),
        Err(WorkspaceProjectionError::OwnerBorrow)
    ));
    drop(owner);
    Ok(())
}
