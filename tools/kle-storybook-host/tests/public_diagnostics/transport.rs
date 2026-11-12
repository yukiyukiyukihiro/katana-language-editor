use katana_ui_core::{
    egui::text_command_surface::{
        EguiTextCommandSurfaceRootEventBatchDispatchError,
        EguiTextCommandSurfaceRootEventTransport, KucRootEventBatchDispatcher,
        KucRootEventBatchForwarder,
    },
    molecule::{
        DiagnosticsListEvent,
        command_chrome::{
            CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
        },
        selection::ContextMenuEvent,
    },
    text_surface::TextSurfaceEvent,
};
use std::convert::Infallible;

#[derive(Default)]
pub(super) struct DiagnosticDispatch {
    pub(super) delivered: Vec<DiagnosticsListEvent>,
}

impl KucRootEventBatchForwarder for DiagnosticDispatch {
    type Error = EguiTextCommandSurfaceRootEventBatchDispatchError<Infallible>;

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        transport.dispatch_once(self).map(|_| ())
    }
}

impl KucRootEventBatchDispatcher for DiagnosticDispatch {
    type Error = Infallible;

    fn dispatch_diagnostics_list_events(
        &mut self,
        events: Vec<DiagnosticsListEvent>,
    ) -> Result<(), Self::Error> {
        self.delivered.extend(events);
        Ok(())
    }

    fn dispatch_text_events(&mut self, _: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_toolbar_events(
        &mut self,
        _: Vec<CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_floating_events(
        &mut self,
        _: Vec<FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_search_events(
        &mut self,
        _: Vec<CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_context_menu_events(
        &mut self,
        _: Vec<ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
}
