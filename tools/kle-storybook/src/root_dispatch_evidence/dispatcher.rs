use super::StorybookGenericRootForwarder;

impl katana_ui_core::egui::text_command_surface::KucRootEventBatchDispatcher
    for StorybookGenericRootForwarder
{
    type Error = std::convert::Infallible;

    fn dispatch_global_action_events(
        &mut self,
        events: std::vec::Vec<katana_ui_core::egui::text_command_surface::KucGlobalActionEvent>,
    ) -> std::result::Result<(), Self::Error> {
        self.global_action_events.extend(events.iter().cloned());
        self.callbacks.record(katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventChildClass::GlobalAction, events.len());
        ::std::result::Result::Ok(())
    }

    fn dispatch_text_events(
        &mut self,
        events: std::vec::Vec<katana_ui_core::text_surface::TextSurfaceEvent>,
    ) -> std::result::Result<(), Self::Error> {
        self.callbacks.record(katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventChildClass::Text, events.len());
        ::std::result::Result::Ok(())
    }

    fn dispatch_toolbar_events(
        &mut self,
        events: std::vec::Vec<katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent>,
    ) -> std::result::Result<(), Self::Error> {
        self.callbacks.record(katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventChildClass::Toolbar, events.len());
        ::std::result::Result::Ok(())
    }

    fn dispatch_floating_events(
        &mut self,
        events: std::vec::Vec<
            katana_ui_core::molecule::command_chrome::FloatingCommandToolbarEvent,
        >,
    ) -> std::result::Result<(), Self::Error> {
        self.callbacks.record(katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventChildClass::Floating, events.len());
        ::std::result::Result::Ok(())
    }

    fn dispatch_search_events(
        &mut self,
        events: std::vec::Vec<katana_ui_core::molecule::command_chrome::CommandChromeSearchEvent>,
    ) -> std::result::Result<(), Self::Error> {
        self.callbacks.record(katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventChildClass::Search, events.len());
        ::std::result::Result::Ok(())
    }

    fn dispatch_context_menu_events(
        &mut self,
        events: std::vec::Vec<katana_ui_core::molecule::selection::ContextMenuEvent>,
    ) -> std::result::Result<(), Self::Error> {
        self.callbacks.record(katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventChildClass::ContextMenu, events.len());
        ::std::result::Result::Ok(())
    }

    fn dispatch_status_bar_events(
        &mut self,
        events: std::vec::Vec<katana_ui_core::molecule::StatusBarEvent>,
    ) -> std::result::Result<(), Self::Error> {
        self.callbacks.record(katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventChildClass::StatusBar, events.len());
        ::std::result::Result::Ok(())
    }

    fn dispatch_diagnostics_list_events(
        &mut self,
        events: std::vec::Vec<katana_ui_core::molecule::DiagnosticsListEvent>,
    ) -> std::result::Result<(), Self::Error> {
        self.callbacks.record(katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventChildClass::DiagnosticsList, events.len());
        ::std::result::Result::Ok(())
    }

    fn dispatch_selection_dialog_events(
        &mut self,
        events: std::vec::Vec<katana_ui_core::egui::text_command_surface::SelectionDialogEvent>,
    ) -> std::result::Result<(), Self::Error> {
        self.callbacks.record(katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventChildClass::SelectionDialog, events.len());
        ::std::result::Result::Ok(())
    }
}
