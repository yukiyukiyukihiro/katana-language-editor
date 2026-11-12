use crate::{
    commands::{CommandCatalog, CommandSpec},
    host::State,
    icons::CommandIcons,
};
use katana_ui_core::{
    egui::context_menu::{ContextMenuPresentation, ContextMenuPresentationItem},
    molecule::selection::ContextMenuItemKind,
};

pub(crate) struct ContextProjection;

impl ContextProjection {
    pub(crate) fn for_state(state: &State) -> ContextMenuPresentation {
        let readonly = state.snapshot.is_read_only();
        let no_selection = state.snapshot.selection().range().is_empty();
        let mut items = vec![Self::save_item(state)];
        if !readonly && state.storage.is_markdown_file() {
            let mut format = ContextMenuPresentationItem::action("format", "Format");
            format.accessibility_label = "Format".into();
            items.push(format);
        }
        items.push(Self::edit_menu(no_selection));
        items.push(Self::ingest_menu(state.can_pick_image_file()));
        ContextMenuPresentation {
            visible: true,
            items,
        }
    }

    fn edit_menu(no_selection: bool) -> ContextMenuPresentationItem {
        let mut edit = submenu("edit", "Edit");
        for group in ["inline", "headings", "lists", "code", "insert"] {
            for spec in CommandCatalog::operations()
                .iter()
                .filter(|spec| spec.group == group)
            {
                let item = if group == "code" {
                    Self::code_menu(spec)
                } else {
                    command(spec, no_selection)
                };
                edit.children.push(item);
            }
        }
        edit
    }

    fn save_item(state: &State) -> ContextMenuPresentationItem {
        let mut item = unavailable("save", "Save");
        item.enabled = state.storage.can_save();
        item
    }

    fn code_menu(spec: &CommandSpec) -> ContextMenuPresentationItem {
        let mut code = command(spec, false);
        code.kind = ContextMenuItemKind::Submenu;
        code.children = CommandCatalog::code_operations()
            .iter()
            .map(|spec| command(spec, false))
            .collect();
        code
    }

    fn ingest_menu(can_pick_file: bool) -> ContextMenuPresentationItem {
        let mut ingest = submenu("ingest", "Ingest");
        let mut file = unavailable("ingest_file", "Ingest file");
        file.enabled = can_pick_file;
        ingest.children = vec![file, unavailable("ingest_clipboard", "Ingest clipboard")];
        ingest
    }
}

fn command(spec: &CommandSpec, no_selection: bool) -> ContextMenuPresentationItem {
    let mut item = ContextMenuPresentationItem::action(spec.id, spec.label);
    item.accessibility_label = spec.label.to_owned();
    item.icon = Some(CommandIcons::for_operation(spec.operation).icon_props());
    item.enabled = !(no_selection && spec.selection_required);
    item
}

fn unavailable(id: &str, label: &str) -> ContextMenuPresentationItem {
    let mut item = ContextMenuPresentationItem::action(id, label);
    item.accessibility_label = label.to_owned();
    item.enabled = false;
    item
}

fn submenu(id: &str, label: &str) -> ContextMenuPresentationItem {
    let mut item = ContextMenuPresentationItem::action(id, label);
    item.accessibility_label = label.to_owned();
    item.kind = ContextMenuItemKind::Submenu;
    item
}
