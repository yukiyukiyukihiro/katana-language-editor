use crate::{
    commands::{CommandCatalog, CommandSpec},
    host::State,
    icons::CommandIcons,
};
use katana_ui_core::{
    molecule::command_chrome::{
        CommandChromeAction, CommandChromeDisplayMode, CommandChromeDropdown,
        CommandChromeDropdownItem, CommandChromeDropdownTrigger, CommandChromeIcon,
        CommandChromeToolbarPresentation,
    },
    molecule::toolbar::{KeyCombo, ToolbarDensity, ToolbarGroup, ToolbarStrategy},
};

pub(crate) struct ToolbarBuilder<'a> {
    state: &'a State,
}

impl<'a> ToolbarBuilder<'a> {
    pub(crate) fn new(state: &'a State) -> Self {
        Self { state }
    }
    pub(crate) fn build(&self) -> CommandChromeToolbarPresentation {
        let readonly = self.state.snapshot().is_read_only();
        let mut actions = self.history(readonly).to_vec();
        actions.push(
            CommandChromeAction::new("search", "Search")
                .accelerator(KeyCombo::command_or_control("f"))
                .group_id("history"),
        );
        CommandChromeToolbarPresentation {
            actions,
            groups: vec![ToolbarGroup::new("history").label("history")],
            display_mode: CommandChromeDisplayMode::IconLeading,
            density: ToolbarDensity::default(),
            overflow_strategy: ToolbarStrategy::default(),
        }
    }
    fn history(&self, readonly: bool) -> [CommandChromeAction; 2] {
        [
            CommandChromeAction::new("undo", "Undo")
                .disabled(readonly || self.state.history.undo_len() == 0)
                .group_id("history"),
            CommandChromeAction::new("redo", "Redo")
                .disabled(readonly || self.state.history.redo_len() == 0)
                .group_id("history"),
        ]
    }
    pub(crate) fn code_dropdown(readonly: bool) -> CommandChromeAction {
        let menu = CommandCatalog::code_operations().iter().fold(
            CommandChromeDropdown::new(CommandChromeDropdownTrigger::Primary),
            |items, item| {
                items.item(CommandChromeDropdownItem::new(item.id, item.label).disabled(readonly))
            },
        );
        CommandChromeAction::new("code_block", "Code block")
            .icon(CommandChromeIcon::CodeBlock.icon_props())
            .tooltip("Code block")
            .accessibility_label("Code block")
            .dropdown(menu)
            .disabled(readonly)
            .group_id("code")
    }
}
impl ToolbarBuilder<'_> {
    pub(crate) fn authoring_command(
        item: &CommandSpec,
        readonly: bool,
        no_selection: bool,
    ) -> CommandChromeAction {
        CommandChromeAction::new(item.id, item.label)
            .icon(CommandIcons::for_operation(item.operation).icon_props())
            .tooltip(item.label)
            .accessibility_label(item.label)
            .disabled(readonly || (no_selection && item.selection_required))
            .group_id(item.group)
    }
}
