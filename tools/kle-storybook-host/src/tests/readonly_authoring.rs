use crate::{FunctionalEditorHost, HostError, effects::HostEffectApplier, event_batch::EventBatch};
use katana_language_editor::{
    editing::{ByteSelection, EditingError},
    markdown::MarkdownOperation,
};
use katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent::CommandActivated;
use std::{error::Error, fs};

const AUTHORING_COMMANDS: [&str; 31] = [
    "bold",
    "italic",
    "strikethrough",
    "inline_code",
    "heading1",
    "heading2",
    "heading3",
    "bullet_list",
    "numbered_list",
    "blockquote",
    "code_block",
    "horizontal_rule",
    "insert_link",
    "insert_table",
    "code_text",
    "code_markdown",
    "code_bash",
    "code_zsh",
    "code_mermaid",
    "code_drawio",
    "code_plantuml",
    "code_json",
    "code_yaml",
    "code_toml",
    "code_rust",
    "code_typescript",
    "code_javascript",
    "code_python",
    "code_html",
    "code_css",
    "code_sql",
];

fn apply(host: &FunctionalEditorHost, commands: &[&str]) -> Result<(), HostError> {
    let shared = host.shared();
    let (revision, projection) = {
        let state = shared.borrow();
        (state.snapshot.revision(), state.latest_projection_revision)
    };
    HostEffectApplier::apply_batch(
        &shared,
        revision,
        projection,
        EventBatch {
            text: Vec::new(),
            toolbar: commands
                .iter()
                .map(|id| CommandActivated {
                    action_id: (*id).into(),
                })
                .collect(),
            search: Vec::new(),
        },
    )
}

#[test]
fn readonly_authoring_batch_preserves_document_history_and_file() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("reference.md");
    fs::write(&path, "original document")?;
    let host = FunctionalEditorHost::with_file(&path, true)?;
    host.shared()
        .borrow_mut()
        .move_selection(ByteSelection::new(0, 8))?;
    let before = host.state();

    apply(&host, &AUTHORING_COMMANDS)?;

    assert_eq!(host.state(), before);
    assert_eq!(fs::read(&path)?, b"original document");
    Ok(())
}

#[test]
fn readonly_unknown_command_still_rejects_the_batch() -> Result<(), Box<dyn Error>> {
    let host = FunctionalEditorHost::with_document("reference", true)?;
    let before = host.state();

    assert!(matches!(
        apply(&host, &["bold", "unknown"]),
        Err(HostError::UnsupportedEvent)
    ));
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn editable_authoring_command_still_changes_document_and_history() -> Result<(), Box<dyn Error>> {
    let host = FunctionalEditorHost::with_document("text", false)?;
    host.shared()
        .borrow_mut()
        .move_selection(ByteSelection::new(0, 4))?;

    apply(&host, &["bold"])?;

    let state = host.state();
    assert_eq!(state.text, "**text**");
    assert_eq!(state.undo_len, 1);
    assert!(state.dirty);
    Ok(())
}

#[test]
fn low_level_readonly_operation_still_rejects() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("reference", true)?;
    let before = host.state();
    assert!(matches!(
        host.shared()
            .borrow_mut()
            .apply_operation(MarkdownOperation::Bold),
        Err(HostError::Editing(EditingError::ReadOnly))
    ));
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn markdown_file_shows_format_only_when_editable() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    fs::write(&path, "text")?;
    for readonly in [false, true] {
        let host = FunctionalEditorHost::with_file(&path, readonly)?;
        let shared = host.shared();
        let menu = crate::context::ContextProjection::for_state(&shared.borrow());
        assert_eq!(
            menu.items.iter().any(|item| item.id.as_str() == "format"),
            !readonly
        );
    }
    Ok(())
}
