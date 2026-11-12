use crate::{commands::CommandCatalog, host::State, toolbar::ToolbarBuilder};
use katana_ui_core::{
    egui::text_command_surface::EguiTextCommandSurfaceFloatingPresentation,
    molecule::command_chrome::{
        CommandChromeAction, CommandChromeDisplayMode, CommandChromeIcon,
        CommandChromeToolbarPresentation, FloatingCommandToolbarVisibility,
    },
    molecule::toolbar::{ToolbarDensity, ToolbarGroup, ToolbarStrategy},
};

pub(crate) struct FloatingBuilder<'a> {
    state: &'a State,
}

impl<'a> FloatingBuilder<'a> {
    pub(crate) fn new(state: &'a State) -> Self {
        Self { state }
    }

    pub(crate) fn build(&self) -> EguiTextCommandSurfaceFloatingPresentation {
        let readonly = self.state.snapshot().is_read_only();
        let no_selection = self.state.snapshot().selection().range().is_empty();
        let actions = CommandCatalog::operations()
            .iter()
            .filter(|item| item.id != "code_block" && item.group != "insert")
            .map(|item| ToolbarBuilder::authoring_command(item, readonly, no_selection))
            .collect::<Vec<_>>();
        let mut actions = actions;
        actions.push(ToolbarBuilder::code_dropdown(readonly));
        actions.push(Self::image_action(self.state.can_pick_image_file()));
        EguiTextCommandSurfaceFloatingPresentation {
            toolbar: CommandChromeToolbarPresentation {
                actions,
                groups: ["inline", "headings", "lists", "code", "ingest"]
                    .into_iter()
                    .map(|name| ToolbarGroup::new(name).label(name))
                    .collect(),
                display_mode: CommandChromeDisplayMode::IconOnly,
                density: ToolbarDensity::Compact,
                overflow_strategy: ToolbarStrategy::default(),
            },
            visibility: if readonly {
                FloatingCommandToolbarVisibility::Closed
            } else {
                FloatingCommandToolbarVisibility::VisibleAtCaret
            },
        }
    }

    fn image_action(can_pick_file: bool) -> CommandChromeAction {
        CommandChromeAction::new("ingest_file", "Insert image")
            .icon(CommandChromeIcon::Image.icon_props())
            .tooltip("Insert image")
            .accessibility_label("Insert image")
            .disabled(!can_pick_file)
            .group_id("ingest")
    }
}
