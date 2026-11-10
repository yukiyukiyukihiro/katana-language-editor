use super::{Fixture, REVISION, TestResult, mode, query, seeded};
use katana_ui_core::egui::text_command_surface::{
    KucDialogControls, SearchResultMode, SearchResultProjection, SelectionDialogProjection,
    SelectionDialogProjectionLease,
};

#[test]
fn history_rows_mount_in_the_actual_kuc_root_without_document_effects() -> TestResult {
    let fixture = Fixture::new("alpha beta 日本語⭐️")?;
    let mut session = seeded(&fixture)?;
    session.apply_input_frame(&[query("")], REVISION, Some(&fixture.snapshot))?;
    let (rows, _) = session.project_history(REVISION)?.into_parts();
    assert_eq!(rows.len(), 3);
    let lease = history_lease(rows)?;
    let host = crate::FunctionalEditorHost::new()?;
    let before = host.state();
    let mut editor = crate::LeaseProvider::new(host.clone())
        .editor()
        .map_err(|error| format!("{error:?}"))?;
    assert!(editor.synchronize_selection_dialog(lease)?);
    assert_eq!(host.state(), before);
    Ok(())
}

fn history_lease(
    history: Vec<katana_ui_core::egui::text_command_surface::SearchResultRow>,
) -> TestResult<SelectionDialogProjectionLease> {
    let mode = SearchResultMode {
        target: mode(),
        label: "Markdown".into(),
        query: String::new(),
        include: None,
        exclude: None,
        options: Vec::new(),
        history,
        results: Vec::new(),
        searched: false,
    };
    Ok(SelectionDialogProjectionLease::new(
        REVISION,
        "Search",
        controls(),
        SelectionDialogProjection::Search(SearchResultProjection {
            modes: vec![mode],
            active_mode: super::mode(),
        }),
    )?)
}

fn controls() -> KucDialogControls {
    KucDialogControls {
        cancel: "Cancel".into(),
        select: "Select".into(),
        search: "Search".into(),
        include: "Include".into(),
        exclude: "Exclude".into(),
        clear_history: "Clear".into(),
        delete_history: "Delete".into(),
        empty: "Empty".into(),
    }
}
