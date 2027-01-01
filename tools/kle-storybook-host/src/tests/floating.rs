use crate::{commands::CommandCatalog, floating::FloatingBuilder, host::FunctionalEditorHost};
use katana_ui_core::{
    egui::text_command_surface::EguiTextCommandSurfaceFloatingPresentation,
    molecule::command_chrome::{CommandChromeDisplayMode, FloatingCommandToolbarVisibility},
    molecule::toolbar::ToolbarDensity,
};

const REFERENCE_TRIGGER_IDS: [&str; 12] = [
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
    "ingest_file",
];

fn presentation(
    read_only: bool,
    selection: (usize, usize),
) -> Result<EguiTextCommandSurfaceFloatingPresentation, String> {
    let host = FunctionalEditorHost::with_document("text", read_only)
        .map_err(|error| error.to_string())?;
    let mut state = host.shared().borrow_mut().clone();
    state
        .move_selection(katana_language_editor::editing::ByteSelection::new(
            selection.0,
            selection.1,
        ))
        .map_err(|error| error.to_string())?;
    Ok(FloatingBuilder::new(&state).build())
}

#[test]
fn exposes_compact_icon_only_actions_visible_when_editable() -> Result<(), String> {
    let floating = presentation(false, (0, 0))?;
    assert_eq!(
        floating.toolbar.display_mode,
        CommandChromeDisplayMode::IconOnly
    );
    assert_eq!(floating.toolbar.density, ToolbarDensity::Compact);
    assert_eq!(
        floating.visibility,
        FloatingCommandToolbarVisibility::VisibleAtCaret
    );
    assert_eq!(floating.toolbar.actions.len(), 12);
    Ok(())
}

#[test]
fn editable_caret_and_ranged_selections_use_caret_visibility() -> Result<(), String> {
    for selection in [(0, 0), (0, 4), (4, 0)] {
        let floating = presentation(false, selection)?;
        assert_eq!(
            floating.visibility,
            FloatingCommandToolbarVisibility::VisibleAtCaret,
            "selection: {selection:?}"
        );
    }
    Ok(())
}

#[test]
fn readonly_caret_remains_closed() -> Result<(), String> {
    let floating = presentation(true, (2, 2))?;
    assert_eq!(
        floating.visibility,
        FloatingCommandToolbarVisibility::Closed
    );
    Ok(())
}

#[test]
fn disables_only_selection_required_inline_actions_for_caret() -> Result<(), String> {
    let floating = presentation(false, (0, 0))?;
    let actions = floating.toolbar.actions;
    for action in actions
        .iter()
        .filter(|action| !matches!(action.id().as_str(), "code_block" | "ingest_file"))
    {
        assert_eq!(
            action.disabled_model(),
            CommandCatalog::operations()
                .iter()
                .find(|item| item.id == action.id().as_str())
                .ok_or_else(|| format!("unknown authoring action: {}", action.id().as_str()))?
                .selection_required,
            "{}",
            action.id().as_str()
        );
    }
    Ok(())
}

#[test]
fn readonly_disables_every_action_and_remains_closed() -> Result<(), String> {
    let floating = presentation(true, (0, 4))?;
    assert_eq!(
        floating.visibility,
        FloatingCommandToolbarVisibility::Closed
    );
    assert!(
        floating
            .toolbar
            .actions
            .iter()
            .all(|action| action.disabled_model())
    );
    Ok(())
}

#[test]
fn matches_reference_trigger_order_and_code_menu() -> Result<(), String> {
    let floating = presentation(false, (0, 4))?;
    let actions = floating.toolbar.actions;
    let actual = actions
        .iter()
        .map(|action| action.id().as_str())
        .collect::<Vec<_>>();
    assert_eq!(actual, REFERENCE_TRIGGER_IDS);
    assert!(actions.iter().all(|action| action.icon_model().is_some()));
    assert_eq!(CommandCatalog::code_operations().len(), 17);
    let code = actions
        .iter()
        .find(|action| action.id().as_str() == "code_block")
        .ok_or_else(|| "floating catalog omitted code dropdown".to_owned())?;
    assert_eq!(code.id().as_str(), "code_block");
    let code_menu = code
        .dropdown_model()
        .ok_or_else(|| "code dropdown omitted its menu".to_owned())?;
    assert_eq!(code_menu.items().len(), 17);
    Ok(())
}

#[test]
fn unconnected_image_io_is_not_presented_as_a_working_command() -> Result<(), String> {
    let floating = presentation(false, (0, 4))?;
    let image = floating
        .toolbar
        .actions
        .iter()
        .find(|action| action.id().as_str() == "ingest_file")
        .ok_or_else(|| "floating toolbar omitted image trigger".to_owned())?;
    assert!(image.disabled_model());
    assert!(image.icon_model().is_some());
    Ok(())
}
