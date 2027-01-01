use crate::text_document_registry::tests::TestResult;
use crate::text_document_registry::tests::explicit_text;
use crate::{DocumentState, TextDocumentRegistry};
use std::{cell::RefCell, path::PathBuf, rc::Rc};

type SharedState = Rc<RefCell<crate::host::State>>;
type EffectSlot = Rc<RefCell<Option<String>>>;

pub(super) struct HostCapture {
    host: crate::FunctionalEditorHost,
    shared_state: SharedState,
    effect_slot: EffectSlot,
    effect_value: Option<String>,
    document: DocumentState,
    saved_revision: u64,
    pending_save_revision: Option<u64>,
    latest_projection_revision: u64,
}

pub(super) fn capture_hosts(registry: &TextDocumentRegistry) -> TestResult<Vec<HostCapture>> {
    registry.records.iter().map(capture_host).collect()
}

fn capture_host(record: &crate::text_document_registry::Record) -> TestResult<HostCapture> {
    let state = explicit_text(record)?.shared();
    let borrowed = state.borrow();
    let effect_slot = explicit_text(record)?.effect_error_slot();
    let effect_value = effect_slot.borrow().clone();
    Ok(HostCapture {
        host: explicit_text(record)?.clone(),
        shared_state: state.clone(),
        effect_value,
        effect_slot,
        document: explicit_text(record)?.state(),
        saved_revision: borrowed.saved_revision,
        pending_save_revision: borrowed.pending_save_revision,
        latest_projection_revision: borrowed.latest_projection_revision,
    })
}

pub(super) fn capture_recent_queue(registry: &TextDocumentRegistry) -> Vec<(PathBuf, bool)> {
    registry
        .recently_closed()
        .map(|(path, pin)| (path.to_path_buf(), pin))
        .collect()
}

pub(super) fn assert_effect_values(hosts: &[HostCapture]) {
    let expected = ["effect-3", "effect-2", "effect-2", "effect-3"];
    assert_eq!(hosts.len(), expected.len());
    for (saved, expected) in hosts.iter().zip(expected) {
        assert_eq!(saved.effect_value.as_deref(), Some(expected));
    }
}

pub(super) fn assert_recent_values(recent: &[(PathBuf, bool)], paths: &[PathBuf; 2]) {
    assert_eq!(
        recent,
        &vec![
            (paths[1].clone(), true),
            (PathBuf::from("closed.md"), false),
            (paths[1].clone(), false)
        ]
    );
}

pub(super) fn assert_unchanged(
    registry: &TextDocumentRegistry,
    hosts: &[HostCapture],
    recent: &[(PathBuf, bool)],
) -> TestResult {
    assert_eq!(capture_recent_queue(registry), recent);
    for (record, saved) in registry.records.iter().zip(hosts) {
        assert_host_unchanged(record, saved)?;
    }
    Ok(())
}

fn assert_host_unchanged(
    record: &crate::text_document_registry::Record,
    saved: &HostCapture,
) -> TestResult {
    assert!(Rc::ptr_eq(
        &saved.shared_state,
        &explicit_text(record)?.shared()
    ));
    assert!(Rc::ptr_eq(&saved.shared_state, &saved.host.shared()));
    assert!(Rc::ptr_eq(
        &saved.effect_slot,
        &explicit_text(record)?.effect_error_slot()
    ));
    assert!(Rc::ptr_eq(
        &saved.effect_slot,
        &saved.host.effect_error_slot()
    ));
    assert_eq!(saved.host.last_effect_error(), saved.effect_value);
    assert_eq!(explicit_text(record)?.state(), saved.document);
    assert_internal_state(saved)?;
    Ok(())
}

fn assert_internal_state(saved: &HostCapture) -> TestResult {
    let state = saved.shared_state.borrow();
    assert_eq!(state.saved_revision, saved.saved_revision);
    assert_eq!(state.pending_save_revision, saved.pending_save_revision);
    assert_eq!(
        state.latest_projection_revision,
        saved.latest_projection_revision
    );
    Ok(())
}
