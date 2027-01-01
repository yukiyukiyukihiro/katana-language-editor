use super::tests::fixture::Fixture;
use super::{WorkspaceEffectScope, WorkspaceLeaseProvider};
use crate::{SelectionIntent, WorkspaceAppOwner, event_batch::EventBatch};
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::{
    egui::text_command_surface::{EguiTextCommandSurfaceRootFactory, KucOpaqueHostEffectBatch},
    molecule::{
        command_chrome::{CommandChromeSearchEvent, CommandChromeToolbarEvent},
        structured::{
            SearchControlStripEvent as Strip, SearchNavigationDirection as Direction,
            SearchOptionKind,
        },
    },
};
use std::{cell::RefCell, error::Error, path::Path, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;

#[path = "document_search_tests/lifecycle.rs"]
mod lifecycle;

#[path = "document_search_tests/immediate_view.rs"]
mod immediate_view;

#[path = "document_search_tests/input_cases.rs"]
mod input_cases;
use input_cases::configure_search;

fn project(owner: &Rc<RefCell<WorkspaceAppOwner>>) -> TestResult {
    let mut provider = WorkspaceLeaseProvider::new(Rc::clone(owner));
    let lease = provider
        .retain_lease()
        .map_err(|error| format!("{error:?}"))?;
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .map_err(|error| format!("{error:?}"))?;
    Ok(())
}

fn effect(
    owner: &Rc<RefCell<WorkspaceAppOwner>>,
    batch: EventBatch,
) -> Result<KucOpaqueHostEffectBatch, Box<dyn Error>> {
    let current = owner.try_borrow()?;
    let host = current.coordinator.active_host().ok_or("active host")?;
    let scope = WorkspaceEffectScope::new(
        owner,
        current.binding_stamp()?,
        current.projection.revision,
        current.projection.outcome.clone(),
    );
    Ok(scope.effect(host.state().revision, batch))
}

fn search(events: Vec<Strip>) -> EventBatch {
    EventBatch {
        text: Vec::new(),
        toolbar: Vec::new(),
        search: events
            .into_iter()
            .map(|event| CommandChromeSearchEvent::Strip { event })
            .collect(),
    }
}

fn select(
    owner: &Rc<RefCell<WorkspaceAppOwner>>,
    path: &Path,
    intent: SelectionIntent,
) -> TestResult {
    owner
        .borrow_mut()
        .select_document(path, intent)?
        .binding_epoch?;
    Ok(())
}

fn consume(batch: KucOpaqueHostEffectBatch) -> TestResult {
    batch.consume_once().map_err(|error| format!("{error:?}"))?;
    Ok(())
}

fn start_search(owner: &Rc<RefCell<WorkspaceAppOwner>>) -> TestResult {
    let mut open = search(Vec::new());
    open.toolbar
        .push(CommandChromeToolbarEvent::CommandActivated {
            action_id: "search".into(),
        });
    consume(effect(owner, open)?)
}

#[test]
fn document_search_workspace_binding_carries_session_and_recomputes() -> TestResult {
    let fixture = Fixture::new(Some(0))?;
    let a = fixture.directory.path().join("a.md");
    let b = fixture.directory.path().join("b.md");
    let owner = Rc::new(RefCell::new(fixture.owner));
    project(&owner)?;
    start_search(&owner)?;
    configure_search(&owner)?;
    consume(effect(
        &owner,
        search(vec![Strip::SearchNavigationRequested {
            direction: Direction::Next,
        }]),
    )?)?;
    project(&owner)?;
    assert_eq!(
        owner.borrow().view().search?.ok_or("search")?.active_index,
        Some(1)
    );
    assert_switched_results(&owner, &a, &b)
}

fn assert_switched_results(
    owner: &Rc<RefCell<WorkspaceAppOwner>>,
    a: &Path,
    b: &Path,
) -> TestResult {
    select(owner, b, SelectionIntent::Foreground)?;
    project(owner)?;
    let b_view = owner.borrow().view().search?.ok_or("search")?;
    assert!(b_view.visible && b_view.regex && b_view.case_sensitive);
    assert_eq!(b_view.query, "a|b");
    assert_eq!(b_view.replacement, "replacement");
    assert_eq!(b_view.matches.as_ref().map(Vec::len), Some(1));
    assert_eq!(b_view.active_index, Some(0));
    select(owner, a, SelectionIntent::Foreground)?;
    project(owner)?;
    let a_view = owner.borrow().view().search?.ok_or("search")?;
    assert_eq!(a_view.matches.as_ref().map(Vec::len), Some(2));
    assert_eq!(a_view.active_index, Some(0));
    Ok(())
}

#[test]
fn document_search_workspace_stale_and_rejected_batch_do_not_leak() -> TestResult {
    let fixture = Fixture::new(Some(0))?;
    let b = fixture.directory.path().join("b.md");
    let owner = Rc::new(RefCell::new(fixture.owner));
    project(&owner)?;
    let stale = effect(
        &owner,
        search(vec![Strip::SearchQueryChanged("stale".into())]),
    )?;
    let before = fixture.hosts[0].state();
    let session = owner.borrow().document_search.clone();
    let log = lifecycle::clear_log(&owner);
    let rejected = input_cases::rejected_batch();
    assert_rejected_batch_isolated(&owner, rejected, &log, &fixture.hosts[0], &before, &session)?;
    select(&owner, &b, SelectionIntent::Foreground)?;
    project(&owner)?;
    let before_b = fixture.hosts[1].state();
    let session_b = owner.borrow().document_search.clone();
    let _ = log.drain();
    consume(stale)?;
    lifecycle::assert_rejected(&log, crate::WorkspaceRejection::BindingChanged);
    assert_eq!(fixture.hosts[1].state(), before_b);
    assert_eq!(owner.borrow().document_search, session_b);
    assert_eq!(owner.borrow().view().search?.ok_or("search")?.query, "");
    Ok(())
}
fn assert_rejected_batch_isolated(
    owner: &Rc<RefCell<WorkspaceAppOwner>>,
    rejected: EventBatch,
    log: &crate::WorkspaceEffectLog,
    host: &crate::FunctionalEditorHost,
    before: &crate::host::DocumentState,
    session: &super::super::document_search::DocumentSearchSession,
) -> TestResult {
    assert!(effect(owner, rejected)?.consume_once().is_err());
    lifecycle::assert_unsupported_fault(log);
    assert_eq!(host.state(), *before);
    assert_eq!(owner.borrow().document_search, session.clone());
    assert_eq!(owner.borrow().view().search?.ok_or("search")?.query, "");
    Ok(())
}

#[test]
fn document_search_workspace_background_and_readonly() -> TestResult {
    let fixture = Fixture::new(Some(0))?;
    let b = fixture.directory.path().join("b.md");
    let owner = Rc::new(RefCell::new(fixture.owner));
    project(&owner)?;
    start_search(&owner)?;
    configure_search(&owner)?;
    consume(effect(
        &owner,
        search(vec![Strip::SearchNavigationRequested {
            direction: Direction::Next,
        }]),
    )?)?;
    select(&owner, &b, SelectionIntent::Background)?;
    project(&owner)?;
    let view = owner.borrow().view().search?.ok_or("search")?;
    assert_eq!(view.query, "a|b");
    assert_eq!(view.active_index, Some(1));
    lifecycle::assert_readonly_rejection(&owner, &b, &fixture.hosts[1])
}
