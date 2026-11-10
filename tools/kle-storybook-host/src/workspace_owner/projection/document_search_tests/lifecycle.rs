use super::*;
use crate::{WorkspaceEffectLog, WorkspaceEffectOutcome, WorkspaceRejection};
use katana_ui_core::molecule::structured::SearchReplaceScope;

pub(super) fn clear_log(owner: &Rc<RefCell<WorkspaceAppOwner>>) -> WorkspaceEffectLog {
    let log = owner.borrow().projection.outcome.clone();
    let _ = log.drain();
    log
}

pub(super) fn assert_rejected(log: &WorkspaceEffectLog, expected: WorkspaceRejection) {
    assert!(
        matches!(log.drain().as_slice(), [WorkspaceEffectOutcome::Rejected(actual)] if *actual == expected)
    );
}

pub(super) fn assert_unsupported_fault(log: &WorkspaceEffectLog) {
    assert!(matches!(
        log.drain().as_slice(),
        [WorkspaceEffectOutcome::Fault(
            super::super::WorkspaceProjectionError::Host(crate::HostError::UnsupportedEvent)
        )]
    ));
}

pub(super) fn assert_readonly_rejection(
    owner: &Rc<RefCell<WorkspaceAppOwner>>,
    b: &Path,
    host: &crate::FunctionalEditorHost,
) -> TestResult {
    select(owner, b, SelectionIntent::Foreground)?;
    project(owner)?;
    let before = host.state();
    let session = owner.borrow().document_search.clone();
    let log = clear_log(owner);
    assert_eq!(
        owner.borrow().view().search?.ok_or("search")?.active_index,
        Some(0)
    );
    let replace = search(vec![
        Strip::SearchQueryChanged("rea".into()),
        Strip::ReplaceRequested {
            scope: SearchReplaceScope::One,
            value: "x".into(),
        },
    ]);
    consume(effect(owner, replace)?)?;
    assert_rejected(&log, WorkspaceRejection::ReadOnly);
    assert_eq!(host.state(), before);
    assert_eq!(owner.borrow().document_search, session);
    assert_eq!(owner.borrow().view().search?.ok_or("search")?.query, "a|b");
    Ok(())
}

#[test]
fn document_search_workspace_hidden_switch_reopens_with_current_document() -> TestResult {
    let fixture = Fixture::new(Some(0))?;
    let b = fixture.directory.path().join("b.md");
    let owner = Rc::new(RefCell::new(fixture.owner));
    project(&owner)?;
    start_search(&owner)?;
    configure_search(&owner)?;
    let close = EventBatch {
        text: Vec::new(),
        toolbar: Vec::new(),
        search: vec![CommandChromeSearchEvent::CloseRequested],
    };
    consume(effect(&owner, close)?)?;
    select(&owner, &b, SelectionIntent::Foreground)?;
    project(&owner)?;
    let hidden = owner.borrow().view().search?.ok_or("search")?;
    assert!(!hidden.visible);
    assert_eq!(hidden.query, "a|b");
    start_search(&owner)?;
    let reopened = owner.borrow().view().search?.ok_or("search")?;
    assert_eq!(reopened.matches.as_ref().map(Vec::len), Some(1));
    assert_eq!(reopened.active_index, Some(0));
    Ok(())
}

#[test]
fn document_search_workspace_old_projection_and_revision_rejected() -> TestResult {
    let fixture = Fixture::new(Some(0))?;
    let owner = Rc::new(RefCell::new(fixture.owner));
    project(&owner)?;
    let before = fixture.hosts[0].state();
    let session = owner.borrow().document_search.clone();
    let log = clear_log(&owner);
    let old = effect(
        &owner,
        search(vec![Strip::SearchQueryChanged("old".into())]),
    )?;
    consume(stale_revision(&owner)?)?;
    assert_rejected(&log, WorkspaceRejection::OldEditRevision);
    project(&owner)?;
    let _ = log.drain();
    consume(old)?;
    assert_rejected(&log, WorkspaceRejection::OldProjection);
    assert_eq!(fixture.hosts[0].state(), before);
    assert_eq!(owner.borrow().document_search, session);
    assert_eq!(owner.borrow().view().search?.ok_or("search")?.query, "");
    Ok(())
}

fn stale_revision(
    owner: &Rc<RefCell<WorkspaceAppOwner>>,
) -> Result<KucOpaqueHostEffectBatch, Box<dyn Error>> {
    let current = owner.borrow();
    let host = current.coordinator.active_host().ok_or("host")?;
    let scope = WorkspaceEffectScope::new(
        owner,
        current.binding_stamp()?,
        current.projection.revision,
        current.projection.outcome.clone(),
    );
    Ok(scope.effect(
        host.state().revision + 1,
        search(vec![Strip::SearchQueryChanged("bad".into())]),
    ))
}

#[test]
fn document_search_workspace_closed_document_event_rejected() -> TestResult {
    let fixture = Fixture::new(Some(0))?;
    let b = fixture.directory.path().join("b.md");
    let owner = Rc::new(RefCell::new(fixture.owner));
    project(&owner)?;
    let old = effect(
        &owner,
        search(vec![Strip::SearchQueryChanged("old".into())]),
    )?;
    owner.borrow_mut().force_close_document(0)?.binding_epoch?;
    select(&owner, &b, SelectionIntent::Foreground)?;
    project(&owner)?;
    let before = fixture.hosts[1].state();
    let session = owner.borrow().document_search.clone();
    let log = clear_log(&owner);
    consume(old)?;
    assert_rejected(&log, WorkspaceRejection::BindingChanged);
    assert_eq!(fixture.hosts[1].state(), before);
    assert_eq!(owner.borrow().document_search, session);
    Ok(())
}

#[test]
fn document_search_workspace_invalid_regex_is_accepted_and_remains_derived() -> TestResult {
    let fixture = Fixture::new(Some(0))?;
    let b = fixture.directory.path().join("b.md");
    let owner = Rc::new(RefCell::new(fixture.owner));
    project(&owner)?;
    start_search(&owner)?;
    consume(effect(
        &owner,
        search(vec![
            Strip::SearchOptionChanged {
                option: SearchOptionKind::UseRegex,
                enabled: true,
            },
            Strip::SearchQueryChanged("[".into()),
        ]),
    )?)?;
    let current = owner.borrow().view().search?.ok_or("search")?;
    assert_eq!(current.query, "[");
    assert!(current.validation_error.is_some());
    select(&owner, &b, SelectionIntent::Foreground)?;
    project(&owner)?;
    let switched = owner.borrow().view().search?.ok_or("search")?;
    assert_eq!(switched.query, "[");
    assert!(switched.validation_error.is_some());
    assert!(switched.matches.is_none());
    Ok(())
}

#[test]
fn document_search_workspace_whole_word_option_survives_switch() -> TestResult {
    let fixture = Fixture::new(Some(0))?;
    let b = fixture.directory.path().join("b.md");
    let owner = Rc::new(RefCell::new(fixture.owner));
    project(&owner)?;
    start_search(&owner)?;
    consume(effect(
        &owner,
        search(vec![Strip::SearchOptionChanged {
            option: SearchOptionKind::WholeWord,
            enabled: true,
        }]),
    )?)?;
    select(&owner, &b, SelectionIntent::Foreground)?;
    project(&owner)?;
    assert!(owner.borrow().view().search?.ok_or("search")?.whole_word);
    Ok(())
}
