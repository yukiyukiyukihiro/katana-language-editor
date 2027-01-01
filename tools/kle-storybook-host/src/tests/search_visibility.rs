use crate::{
    effects::HostEffectApplier, event_batch::EventBatch, host::FunctionalEditorHost,
    search_events::SearchEventHandler, toolbar::ToolbarBuilder,
};
use katana_ui_core::molecule::{
    command_chrome::{CommandChromeSearchEvent, CommandChromeToolbarEvent},
    structured::{SearchControlStripEvent as Strip, SearchOptionKind},
};

#[test]
fn search_visibility_preserves_state_across_close_and_reopen() -> Result<(), String> {
    let host =
        FunctionalEditorHost::with_document("alpha", false).map_err(|error| error.to_string())?;
    assert_initial_search(&host)?;
    open_search(&host)?;
    set_search_values(&host)?;
    assert_preserved_search(&host, true)?;
    SearchEventHandler::apply_events(
        &mut host.shared().borrow_mut(),
        &[CommandChromeSearchEvent::CloseRequested],
    )
    .map_err(|error| error.to_string())?;
    assert_preserved_search(&host, false)?;
    open_search(&host)?;
    assert_preserved_search(&host, true)
}

fn assert_initial_search(host: &FunctionalEditorHost) -> Result<(), String> {
    let shared = host.shared();
    let state = shared.borrow();
    assert!(!state.search_visible);
    let results = state
        .search_results
        .as_ref()
        .ok_or("initial results absent")?;
    assert!(results.matches().is_empty());
    Ok(())
}

fn set_search_values(host: &FunctionalEditorHost) -> Result<(), String> {
    let query = Strip::SearchQueryChanged("alpha".into());
    let case = Strip::SearchOptionChanged {
        option: SearchOptionKind::MatchCase,
        enabled: true,
    };
    let replacement = Strip::ReplaceValueChanged("omega".into());
    let events = [query, case, replacement].map(|event| CommandChromeSearchEvent::Strip { event });
    SearchEventHandler::apply_events(&mut host.shared().borrow_mut(), &events)
        .map_err(|error| error.to_string())
}

fn assert_preserved_search(host: &FunctionalEditorHost, visible: bool) -> Result<(), String> {
    let shared = host.shared();
    let state = shared.borrow();
    assert_eq!(state.search_visible, visible);
    let search = state.search.as_ref().ok_or("search state was cleared")?;
    assert_eq!(search.query, "alpha");
    assert!(search.case_sensitive);
    assert_eq!(search.replacement, "omega");
    Ok(())
}

#[test]
fn primary_toolbar_contains_only_history_and_search_actions() -> Result<(), String> {
    let host = FunctionalEditorHost::new().map_err(|error| error.to_string())?;
    let state = host.shared();
    let state = state.borrow();
    let toolbar = ToolbarBuilder::new(&state).build();
    let ids = toolbar
        .actions
        .iter()
        .map(|action| action.id().as_str())
        .collect::<Vec<_>>();
    assert_eq!(ids, ["undo", "redo", "search"]);
    let code = ToolbarBuilder::code_dropdown(false);
    assert_eq!(
        code.dropdown_model()
            .ok_or("code dropdown absent")?
            .items()
            .len(),
        17
    );
    Ok(())
}

fn open_search(host: &FunctionalEditorHost) -> Result<(), String> {
    let state = host.shared();
    let borrowed = state.borrow();
    let batch = EventBatch {
        text: Vec::new(),
        toolbar: vec![CommandChromeToolbarEvent::CommandActivated {
            action_id: "search".into(),
        }],
        search: Vec::new(),
    };
    let revision = borrowed.snapshot().revision();
    let projection_revision = borrowed.latest_projection_revision;
    drop(borrowed);
    HostEffectApplier::apply_batch(&state, revision, projection_revision, batch)
        .map_err(|error| error.to_string())
}
