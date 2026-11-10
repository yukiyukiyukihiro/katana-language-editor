use crate::host::FunctionalEditorHost;
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::{
    molecule::command_chrome::CommandChromeSearchEvent, text_surface::TextSurfaceEvent,
};

#[test]
fn cloned_providers_share_monotonic_revisions_and_reject_old_effect_atomically()
-> Result<(), String> {
    let host =
        FunctionalEditorHost::with_document("語 語", false).map_err(|error| error.to_string())?;
    issue_cloned_provider_leases(&host)?;
    let state = host.shared();
    let (document_revision, projection_revision, selection, query) = {
        let current = state.borrow();
        (
            current.snapshot().revision(),
            current.latest_projection_revision,
            current.snapshot().selection(),
            current.search.as_ref().map(|item| item.query.clone()),
        )
    };
    let result = crate::effects::HostEffectApplier::apply_batch(
        &state,
        document_revision,
        projection_revision - 1,
        old_search_and_selection_batch(),
    );
    assert!(matches!(result, Err(crate::HostError::StaleProjection)));
    let current = state.borrow();
    assert_eq!(current.snapshot().selection(), selection);
    assert_eq!(
        current.search.as_ref().map(|item| item.query.clone()),
        query
    );
    Ok(())
}

fn issue_cloned_provider_leases(host: &FunctionalEditorHost) -> Result<(), String> {
    let mut first = crate::LeaseProvider::new(host.clone());
    let mut second = first.clone();
    let old = first.retain_lease().map_err(|error| format!("{error:?}"))?;
    drop(old);
    let new = second
        .retain_lease()
        .map_err(|error| format!("{error:?}"))?;
    drop(new);
    Ok(())
}

fn old_search_and_selection_batch() -> crate::event_batch::EventBatch {
    crate::event_batch::EventBatch {
        text: vec![TextSurfaceEvent::SelectionChanged {
            selection_start: 0,
            selection_end: 3,
        }],
        toolbar: Vec::new(),
        search: vec![CommandChromeSearchEvent::Strip {
            event:
                katana_ui_core::molecule::structured::SearchControlStripEvent::SearchQueryChanged(
                    "old".into(),
                ),
        }],
    }
}
