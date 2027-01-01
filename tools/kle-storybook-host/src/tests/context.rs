use crate::{
    context::ContextProjection,
    host::{FunctionalEditorHost, HostError},
};
use katana_language_editor::editing::ByteSelection;
use katana_ui_core::{
    egui::context_menu::{ContextMenuPresentation, ContextMenuPresentationItem},
    molecule::selection::ContextMenuItemKind,
};

const EDIT_IDS: [&str; 14] = [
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
];
const CODE_IDS: [&str; 17] = [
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

fn presentation(
    readonly: bool,
    selection: (usize, usize),
) -> Result<ContextMenuPresentation, HostError> {
    let host = FunctionalEditorHost::with_document("abcdef", readonly)?;
    let shared = host.shared();
    shared
        .borrow_mut()
        .move_selection(ByteSelection::new(selection.0, selection.1))?;
    let state = shared.borrow();
    Ok(ContextProjection::for_state(&state))
}

fn ids(items: &[ContextMenuPresentationItem]) -> Vec<&str> {
    items.iter().map(|item| item.id.as_str()).collect()
}

#[test]
fn root_items_have_fixed_order_and_unconnected_io_is_disabled() -> Result<(), HostError> {
    let menu = presentation(false, (0, 0))?;
    assert!(menu.visible);
    assert_eq!(ids(&menu.items), ["save", "edit", "ingest"]);
    assert_eq!(
        ids(&menu.items[2].children),
        ["ingest_file", "ingest_clipboard"]
    );
    for item in [
        &menu.items[0],
        &menu.items[2].children[0],
        &menu.items[2].children[1],
    ] {
        assert!(!item.enabled);
        assert_eq!(item.label, item.accessibility_label);
        assert_eq!(item.kind, ContextMenuItemKind::Action);
    }
    assert_eq!(menu.items[1].kind, ContextMenuItemKind::Submenu);
    assert_eq!(menu.items[2].kind, ContextMenuItemKind::Submenu);
    Ok(())
}

#[test]
fn edit_items_and_code_kinds_follow_reference_order() -> Result<(), HostError> {
    let menu = presentation(false, (0, 0))?;
    let edit = &menu.items[1];
    assert_eq!(ids(&edit.children), EDIT_IDS);
    for (index, item) in edit.children.iter().enumerate() {
        assert_eq!(
            item.kind,
            if index == 10 {
                ContextMenuItemKind::Submenu
            } else {
                ContextMenuItemKind::Action
            }
        );
        assert!(item.icon.is_some());
        assert_eq!(item.label, item.accessibility_label);
        assert!(index == 10 || item.children.is_empty());
    }
    let code = &edit.children[10];
    assert_eq!(ids(&code.children), CODE_IDS);
    for item in &code.children {
        assert_eq!(item.kind, ContextMenuItemKind::Action);
        assert!(item.children.is_empty());
        assert!(item.icon.is_some());
        assert_eq!(item.label, item.accessibility_label);
    }
    Ok(())
}

#[test]
fn collapsed_selection_disables_only_inline_actions() -> Result<(), HostError> {
    for selection in [(2, 2), (0, 3), (3, 0)] {
        let menu = presentation(false, selection)?;
        for (index, item) in menu.items[1].children.iter().enumerate() {
            assert_eq!(
                item.enabled,
                selection.0 != selection.1 || index >= 4,
                "{}",
                item.id
            );
            assert!(item.children.iter().all(|child| child.enabled));
        }
    }
    Ok(())
}

#[test]
fn readonly_omits_format_and_matches_reference_authoring_availability() -> Result<(), HostError> {
    for selection in [(2, 2), (0, 3), (3, 0)] {
        let menu = presentation(true, selection)?;
        assert!(menu.visible);
        assert_eq!(ids(&menu.items), ["save", "edit", "ingest"]);
        assert_eq!(ids(&menu.items[1].children), EDIT_IDS);
        assert!(!menu.items[0].enabled);
        assert!(menu.items[2].children.iter().all(|item| !item.enabled));
        for (index, item) in menu.items[1].children.iter().enumerate() {
            assert_eq!(
                item.enabled,
                selection.0 != selection.1 || index >= 4,
                "{}",
                item.id
            );
            assert!(item.children.iter().all(|child| child.enabled));
        }
    }
    Ok(())
}
