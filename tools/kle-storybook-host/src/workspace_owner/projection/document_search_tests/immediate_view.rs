use super::{
    Direction, Fixture, Rc, RefCell, SearchOptionKind, SelectionIntent, Strip, TestResult,
    configure_search, consume, effect, project, search, select, start_search,
};
use katana_ui_core::text_surface::{TextSurfaceEvent, TextSurfaceScrollRequestAcknowledgement};

#[test]
fn document_search_workspace_view_matches_session_before_projection() -> TestResult {
    let fixture = Fixture::new(Some(0))?;
    let b = fixture.directory.path().join("b.md");
    let owner = Rc::new(RefCell::new(fixture.owner));
    project(&owner)?;
    start_search(&owner)?;
    configure_search(&owner)?;
    select(&owner, &b, SelectionIntent::Foreground)?;
    for _ in 0..2 {
        assert_view(&owner, 1, 0)?;
    }
    project(&owner)?;
    assert_view(&owner, 1, 0)?;
    Ok(())
}

fn assert_view(
    owner: &Rc<RefCell<super::WorkspaceAppOwner>>,
    count: usize,
    active: usize,
) -> TestResult {
    let search = owner.borrow().view().search?.ok_or("search")?;
    assert!(search.visible && search.regex && search.case_sensitive && !search.whole_word);
    assert_eq!(search.query, "a|b");
    assert_eq!(search.replacement, "replacement");
    assert_eq!(search.matches.as_ref().map(Vec::len), Some(count));
    assert_eq!(search.active_index, Some(active));
    Ok(())
}

#[test]
fn repeated_views_preserve_active_navigation_and_state() -> TestResult {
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
    for _ in 0..2 {
        assert_view(&owner, 2, 1)?;
    }
    project(&owner)?;
    assert_view(&owner, 2, 1)?;
    select(&owner, &b, SelectionIntent::Foreground)?;
    project(&owner)?;
    select(&owner, &a, SelectionIntent::Foreground)?;
    assert_preview_is_pure(&owner, &fixture.hosts[0])?;
    project(&owner)?;
    assert_view(&owner, 2, 0)?;
    Ok(())
}

fn assert_preview_is_pure(
    owner: &Rc<RefCell<super::WorkspaceAppOwner>>,
    host: &crate::FunctionalEditorHost,
) -> TestResult {
    let shared = host.shared();
    let before = shared.borrow().clone();
    let document = host.state();
    let session = owner.borrow().document_search.clone();
    let binding = owner
        .borrow()
        .search_binding
        .clone()
        .ok_or("search binding")?;
    for _ in 0..2 {
        assert_view(owner, 2, 0)?;
    }
    assert_preview_state(owner, host, &before, document, &session)?;
    assert!(
        owner
            .borrow()
            .search_binding
            .as_ref()
            .is_some_and(|current| current.same_navigation_binding(&binding))
    );
    Ok(())
}

fn assert_preview_state(
    owner: &Rc<RefCell<super::WorkspaceAppOwner>>,
    host: &crate::FunctionalEditorHost,
    before: &crate::host::State,
    document: crate::host::DocumentState,
    session: &crate::workspace_owner::document_search::DocumentSearchSession,
) -> TestResult {
    let pending = before
        .search_navigation
        .pending()
        .ok_or("pending request")?;
    record_rejected_delivery(before, &pending);
    let mut probe = before.search_navigation.clone();
    let current_binding = probe.current_binding();
    let journal = probe.plan_recovery(current_binding);
    assert_eq!(journal.len(), 1);
    let shared = host.shared();
    let after = shared.borrow();
    assert_eq!(host.state(), document);
    assert_state_search_unchanged(before, &after);
    assert_eq!(after.search_navigation.pending(), Some(pending));
    let mut probe = after.search_navigation.clone();
    let current_binding = probe.current_binding();
    assert_eq!(probe.plan_recovery(current_binding), journal);
    assert_eq!(owner.borrow().document_search, session.clone());
    Ok(())
}

fn assert_state_search_unchanged(before: &crate::host::State, after: &crate::host::State) {
    assert_eq!(after.search, before.search);
    assert_eq!(after.search_visible, before.search_visible);
    assert_eq!(after.active_match, before.active_match);
    assert_eq!(result_ranges(after), result_ranges(before));
}

fn result_ranges(state: &crate::host::State) -> Option<Vec<std::ops::Range<usize>>> {
    state.search_results.as_ref().map(|results| {
        results
            .matches()
            .iter()
            .map(|item| item.range.clone())
            .collect()
    })
}

fn record_rejected_delivery(
    state: &crate::host::State,
    pending: &katana_ui_core::text_surface::TextSurfaceScrollRequest,
) {
    let delivery = state.search_navigation.delivery_view();
    delivery
        .capture(&[TextSurfaceEvent::ScrollRequestAcknowledged(
            TextSurfaceScrollRequestAcknowledgement {
                token: pending.token.clone(),
                target_bounds: None,
                scroll_x: 0,
                scroll_y: 0,
            },
        )])
        .reject();
}

#[test]
fn invalid_regex_preview_is_accepted_before_projection() -> TestResult {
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
    select(&owner, &b, SelectionIntent::Foreground)?;
    for _ in 0..2 {
        let view = owner.borrow().view().search?.ok_or("search")?;
        assert_eq!(view.query, "[");
        assert!(view.visible && view.regex && view.validation_error.is_some());
        assert!(view.matches.is_none());
    }
    project(&owner)?;
    let view = owner.borrow().view().search?.ok_or("search")?;
    assert!(view.validation_error.is_some());
    Ok(())
}

#[test]
fn workspace_binding_fault_preserves_typed_source() {
    use std::error::Error;
    let error = crate::HostError::from(crate::WorkspaceOwnerFault::EpochOverflow);
    assert!(matches!(
        error,
        crate::HostError::WorkspaceBinding(crate::WorkspaceOwnerFault::EpochOverflow)
    ));
    assert!(
        error
            .source()
            .is_some_and(|source| source.is::<crate::WorkspaceOwnerFault>())
    );
}
