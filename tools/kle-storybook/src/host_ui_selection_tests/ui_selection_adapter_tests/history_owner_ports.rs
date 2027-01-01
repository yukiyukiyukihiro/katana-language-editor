use super::*;
use kle_storybook_host::{HostError, WorkspaceEffectOutcome, WorkspaceProjectionError};

#[path = "history_owner_ports/after_only.rs"]
mod after_only;
#[path = "history_owner_ports/atomic_staging.rs"]
mod atomic_staging;
#[path = "history_owner_ports/fixture.rs"]
mod fixture;
#[path = "history_owner_ports/invalid_time.rs"]
mod invalid_time;
#[path = "history_owner_ports/render.rs"]
mod render;
#[path = "history_owner_ports/restore_execution.rs"]
mod restore_execution;
#[path = "history_owner_ports/retained_staging.rs"]
mod retained_staging;
#[path = "history_owner_ports/scheduling.rs"]
mod scheduling;
use fixture::Fixture;

const FIRST: f64 = 100.0;
const RAPID: f64 = 100.1;
const UNDO: f64 = 100.2;

#[test]
fn active_history_binding_uses_the_current_document_and_retained_provider() -> TestResult {
    let fixture = Fixture::new()?;
    let binding = fixture
        .provider
        .active_history_binding()?
        .ok_or("missing active history binding")?;
    assert_eq!(binding.document, fixture.host.history_document_id());
    assert_eq!(
        fixture.provider.clone().active_history_binding()?,
        Some(binding)
    );
    let foreign = WorkspaceLeaseProvider::new(Rc::clone(&fixture.owner))
        .active_history_binding()?
        .ok_or("missing foreign history binding")?;
    assert_eq!(foreign.document, binding.document);
    assert_ne!(foreign.root, binding.root);
    Ok(())
}

#[test]
fn real_host_ports_coalesce_rapid_input_in_the_actual_state_owner() -> TestResult {
    let mut fixture = Fixture::new()?;
    fixture.input(FIRST, vec![egui::Event::Text("a".into())])?;
    fixture.input(RAPID, vec![egui::Event::Text("b".into())])?;
    let state = fixture.host.state();
    assert_eq!(state.text, "ab");
    assert_eq!((state.undo_len, state.redo_len), (1, 0));
    assert!(state.dirty);
    fixture.original_disk()
}

#[test]
fn immediate_driver_rejects_a_real_undo_requiring_ui_restore_without_committing_body_or_io()
-> TestResult {
    let mut fixture = Fixture::new()?;
    fixture.input(FIRST, vec![egui::Event::Text("a".into())])?;
    fixture.input(RAPID, vec![egui::Event::Text("b".into())])?;
    let before = fixture.host.state();
    let log = fixture.provider.effect_log()?;
    log.drain();
    let undo =
        crate::functional_run::FunctionalRunState::key(egui::Key::Z, egui::Modifiers::COMMAND);
    assert!(fixture.input(UNDO, undo).is_err());
    assert_eq!(fixture.host.state(), before);
    assert!(matches!(
        log.drain().as_slice(),
        [WorkspaceEffectOutcome::Fault(
            WorkspaceProjectionError::Host(HostError::PendingHistoryRestore)
        )]
    ));
    fixture.original_disk()
}

#[test]
fn host_port_rejects_foreign_document_before_migration_and_changed_root_after_migration()
-> TestResult {
    let mut fixture = Fixture::new()?;
    let before = fixture.host.state();
    let mut foreign = fixture.binding;
    foreign.document = "7f381df7-993a-4802-8a45-88976ae29669".parse()?;
    assert_binding_refused(&fixture, foreign)?;
    assert_eq!(fixture.host.state(), before);
    fixture.input(FIRST, vec![egui::Event::Text("a".into())])?;
    let current = fixture.host.state();
    let mut foreign = fixture.binding;
    foreign.root = "9bbf6808-8390-4351-bf99-f7d947ae1bcb".parse()?;
    assert_binding_refused(&fixture, foreign)?;
    assert_eq!(fixture.host.state(), current);
    fixture.input(RAPID, vec![egui::Event::Text("b".into())])?;
    assert_eq!(fixture.host.state().undo_len, 1);
    fixture.original_disk()
}

fn assert_binding_refused(
    fixture: &Fixture,
    binding: kle_storybook_host::HistoryBinding,
) -> TestResult {
    assert!(matches!(
        fixture
            .host
            .observe_history_before(FIRST, binding, fixture.initial_ui.clone()),
        Err(HostError::History(
            kle_storybook_host::HistoryTransitionError::BindingMismatch
        ))
    ));
    Ok(())
}
