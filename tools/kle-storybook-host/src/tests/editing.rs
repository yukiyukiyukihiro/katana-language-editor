use crate::{commands::CommandCatalog, host::FunctionalEditorHost};
use katana_language_editor::{
    editing::EditTransaction,
    markdown::{MarkdownEditor, MarkdownOperation},
};

#[test]
fn initializes_multiline_japanese_star_document_and_all_commands() -> Result<(), String> {
    let host = FunctionalEditorHost::new().map_err(|error| error.to_string())?;
    let state = host.state();
    assert!(state.text.contains("日本語⭐️"));
    assert!(state.text.contains('\n'));
    assert_eq!(
        CommandCatalog::operations().len() + CommandCatalog::code_operations().len(),
        31
    );
    Ok(())
}

#[test]
fn history_undoes_and_redoes_markdown_transaction() -> Result<(), String> {
    let host =
        FunctionalEditorHost::with_document("語", false).map_err(|error| error.to_string())?;
    let mut state = host.shared().borrow_mut().clone();
    state
        .move_selection(katana_language_editor::editing::ByteSelection::new(0, 3))
        .map_err(|error| error.to_string())?;
    let transaction = MarkdownEditor::transform(state.snapshot(), MarkdownOperation::Bold)
        .map_err(|error| error.to_string())?;
    state
        .apply_transaction(transaction)
        .map_err(|error| error.to_string())?;
    assert_eq!(state.snapshot().text(), "**語**");
    state.undo().map_err(|error| error.to_string())?;
    assert_eq!(state.snapshot().text(), "語");
    state.redo().map_err(|error| error.to_string())?;
    assert_eq!(state.snapshot().text(), "**語**");
    Ok(())
}

#[test]
fn no_op_edit_does_not_create_undo_entry() -> Result<(), String> {
    let host =
        FunctionalEditorHost::with_document("語", false).map_err(|error| error.to_string())?;
    let mut state = host.shared().borrow_mut().clone();
    let original = state.snapshot().clone();
    let transaction = EditTransaction::new(&original, "語", original.selection())
        .map_err(|error| error.to_string())?;
    state
        .apply_transaction(transaction)
        .map_err(|error| error.to_string())?;
    assert_eq!(state.history.undo_len(), 0);
    Ok(())
}

#[test]
fn mutations_need_selection_after_last_change() -> Result<(), String> {
    let host =
        FunctionalEditorHost::with_document("改", false).map_err(|error| error.to_string())?;
    let mut state = host.shared().borrow_mut().clone();
    let change = katana_ui_core::text_surface::TextSurfaceEvent::TextArea(
        katana_ui_core::atom::TextAreaEvent::Change("変更".into()),
    );
    let old_selection = katana_ui_core::text_surface::TextSurfaceEvent::SelectionChanged {
        selection_start: 6,
        selection_end: 6,
    };
    for events in [vec![change.clone()], vec![old_selection, change]] {
        let result = crate::effects::HostEffectApplier::apply_texts(&mut state, events);
        assert!(matches!(
            result,
            Err(crate::HostError::MissingFinalSelection)
        ));
        assert_eq!(state.snapshot().text(), "改");
    }
    Ok(())
}

#[test]
fn text_input_notifications_do_not_mutate_document() -> Result<(), String> {
    let host =
        FunctionalEditorHost::with_document("語", false).map_err(|error| error.to_string())?;
    let mut state = host.shared().borrow_mut().clone();
    crate::effects::HostEffectApplier::apply_texts(
        &mut state,
        vec![
            katana_ui_core::text_surface::TextSurfaceEvent::TextArea(
                katana_ui_core::atom::TextAreaEvent::TextInput("⭐️".into()),
            ),
            katana_ui_core::text_surface::TextSurfaceEvent::TextArea(
                katana_ui_core::atom::TextAreaEvent::EmojiInput { grapheme_count: 1 },
            ),
        ],
    )
    .map_err(|error| error.to_string())?;
    assert_eq!(state.snapshot().text(), "語");
    assert_eq!(state.history.undo_len(), 0);
    Ok(())
}

#[test]
fn read_only_document_rejects_markdown_edits() -> Result<(), String> {
    let host =
        FunctionalEditorHost::with_document("語", true).map_err(|error| error.to_string())?;
    let state = host.shared().borrow_mut().clone();
    assert!(MarkdownEditor::transform(state.snapshot(), MarkdownOperation::Bold).is_err());
    Ok(())
}
