use katana_ui_core::{
    egui::text_command_surface::{
        EguiTextCommandSurfaceRootEventBatchDispatchError,
        EguiTextCommandSurfaceRootEventTransport, KucRootEventBatchDispatcher,
        KucRootEventBatchForwarder,
    },
    molecule::{
        DiagnosticsListEvent, StatusBarEvent,
        command_chrome::{
            CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
        },
        selection::ContextMenuEvent,
    },
    text_surface::{TextSurfaceEvent, TextSurfaceScrollRequestAcknowledgement},
};
type DiagnosticsHandler = Box<dyn FnMut(&DiagnosticsListEvent) -> Result<(), String>>;

pub(super) struct RootDispatch {
    pub(super) diagnostics: Vec<DiagnosticsListEvent>,
    pub(super) status_bar: Vec<StatusBarEvent>,
    pub(super) scroll_acks: Vec<TextSurfaceScrollRequestAcknowledgement>,
    handle_diagnostic: DiagnosticsHandler,
}

impl Default for RootDispatch {
    fn default() -> Self {
        Self::with_diagnostics_handler(|_| Ok(()))
    }
}

impl RootDispatch {
    pub(super) fn with_diagnostics_handler(
        handler: impl FnMut(&DiagnosticsListEvent) -> Result<(), String> + 'static,
    ) -> Self {
        Self {
            diagnostics: Vec::new(),
            status_bar: Vec::new(),
            scroll_acks: Vec::new(),
            handle_diagnostic: Box::new(handler),
        }
    }
}

impl KucRootEventBatchForwarder for RootDispatch {
    type Error = EguiTextCommandSurfaceRootEventBatchDispatchError<String>;

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        transport.dispatch_once(self).map(|_| ())
    }
}

impl KucRootEventBatchDispatcher for RootDispatch {
    type Error = String;

    fn dispatch_diagnostics_list_events(
        &mut self,
        events: Vec<DiagnosticsListEvent>,
    ) -> Result<(), Self::Error> {
        for event in &events {
            (self.handle_diagnostic)(event)?;
        }
        self.diagnostics.extend(events);
        Ok(())
    }

    fn dispatch_status_bar_events(
        &mut self,
        events: Vec<StatusBarEvent>,
    ) -> Result<(), Self::Error> {
        self.status_bar.extend(events);
        Ok(())
    }

    fn dispatch_text_events(&mut self, events: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        self.scroll_acks
            .extend(events.into_iter().filter_map(|event| match event {
                TextSurfaceEvent::ScrollRequestAcknowledged(ack) => Some(ack),
                _ => None,
            }));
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
