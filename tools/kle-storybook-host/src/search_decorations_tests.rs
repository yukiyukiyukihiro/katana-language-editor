use crate::{
    host::{FunctionalEditorHost, HostError},
    search_decorations::{ACTIVE_ROLE, MATCH_ROLE, SearchDecorations},
};
use katana_language_editor::search::SearchError;
use katana_ui_core::egui::text_command_surface::TextCommandSurfaceStyle;

#[test]
fn projects_each_match_with_one_active_role_and_kuc_colors() -> Result<(), String> {
    let decorations = matching_decorations()?;
    assert_eq!(decorations.annotations.len(), 3);
    assert_eq!(
        decorations
            .annotations
            .iter()
            .filter(|a| a.visual_role == ACTIVE_ROLE)
            .count(),
        1
    );
    assert_eq!(
        decorations
            .annotations
            .iter()
            .filter(|a| a.visual_role == MATCH_ROLE)
            .count(),
        2
    );
    assert!(decorations.annotations.iter().any(|a| a.priority > 0));
    Ok(())
}

#[test]
fn colors_come_from_kuc_standard_style() -> Result<(), String> {
    let decorations = matching_decorations()?;
    let style = TextCommandSurfaceStyle::standard().map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        decorations.paints[0].color_rgba,
        style.text_paint.selection_rgba
    );
    assert_eq!(
        decorations.paints[1].color_rgba,
        style.search.active_control_rgba
    );
    Ok(())
}

#[test]
fn missing_active_match_is_not_silently_rendered_as_inactive() -> Result<(), String> {
    let host = FunctionalEditorHost::with_document("語", false).map_err(|e| e.to_string())?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    state.search_visible = true;
    state.search.as_mut().ok_or("search state missing")?.query = "語".into();
    state.refresh_search().map_err(|e| e.to_string())?;
    state.active_match = None;
    assert!(matches!(
        SearchDecorations::for_state(&state),
        Err(HostError::NoActiveSearchMatch)
    ));
    Ok(())
}

#[test]
fn annotations_preserve_utf8_ranges_fill_and_active_priority() -> Result<(), String> {
    use katana_ui_core::{
        text_selection::UiTextSelectionRange, text_surface::TextSurfaceAnnotationStyle,
    };
    let decorations = matching_decorations()?;
    for (index, annotation) in decorations.annotations.iter().enumerate() {
        assert_eq!(
            annotation.range,
            UiTextSelectionRange::new(index * 4, index * 4 + 3)
        );
        assert_eq!(annotation.style, TextSurfaceAnnotationStyle::Fill);
        assert_eq!(annotation.priority, i32::from(index == 1));
        assert_eq!(
            annotation.visual_role,
            if index == 1 { ACTIVE_ROLE } else { MATCH_ROLE }
        );
    }
    Ok(())
}

fn matching_decorations() -> Result<SearchDecorations, String> {
    let host = FunctionalEditorHost::with_document("語 語 語", false).map_err(|e| e.to_string())?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    state.search_visible = true;
    state.search.as_mut().ok_or("search state missing")?.query = "語".into();
    state.refresh_search().map_err(|e| e.to_string())?;
    state.active_match = Some(1);
    SearchDecorations::for_state(&state).map_err(|e| e.to_string())
}

#[test]
fn hidden_and_invalid_search_have_no_annotations() -> Result<(), String> {
    let host = FunctionalEditorHost::with_document("語", false).map_err(|e| e.to_string())?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    state.search_visible = true;
    state.search.as_mut().ok_or("search state missing")?.query = "[".into();
    state.search.as_mut().ok_or("search state missing")?.regex = true;
    state.refresh_search().map_err(|e| e.to_string())?;
    assert!(
        SearchDecorations::for_state(&state)
            .map_err(|e| e.to_string())?
            .annotations
            .is_empty()
    );
    state.search_visible = false;
    state.search_results = None;
    assert!(
        SearchDecorations::for_state(&state)
            .map_err(|e| e.to_string())?
            .annotations
            .is_empty()
    );
    Ok(())
}

#[test]
fn stale_results_and_invalid_active_index_are_rejected() -> Result<(), String> {
    let host = FunctionalEditorHost::with_document("語", false).map_err(|e| e.to_string())?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    state.search_visible = true;
    state.search.as_mut().ok_or("search state missing")?.query = "語".into();
    state.refresh_search().map_err(|e| e.to_string())?;
    state.active_match = Some(2);
    assert!(matches!(
        SearchDecorations::for_state(&state),
        Err(HostError::Search(SearchError::InvalidMatchIndex(2)))
    ));
    state.active_match = Some(0);
    state.snapshot = katana_language_editor::editing::DocumentSnapshot::new(
        "語",
        state.snapshot().selection(),
        2,
        false,
    )
    .map_err(|e| e.to_string())?;
    assert!(matches!(
        SearchDecorations::for_state(&state),
        Err(HostError::Search(SearchError::StaleResults))
    ));
    Ok(())
}

#[test]
fn empty_results_are_empty_and_unknown_missing_results_are_rejected() -> Result<(), String> {
    let host = FunctionalEditorHost::with_document("語", false).map_err(|e| e.to_string())?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    state.search_visible = true;
    state.search.as_mut().ok_or("search state missing")?.query = "不存在".into();
    state.refresh_search().map_err(|e| e.to_string())?;
    assert!(
        SearchDecorations::for_state(&state)
            .map_err(|e| e.to_string())?
            .annotations
            .is_empty()
    );
    state.search_results = None;
    assert!(matches!(
        SearchDecorations::for_state(&state),
        Err(HostError::MissingSearchResults)
    ));
    Ok(())
}
