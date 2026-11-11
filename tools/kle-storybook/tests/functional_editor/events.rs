use katana_ui_core::egui::text_command_surface::{
    KucOpaqueHostEffectBatch, KucOpaqueHostEffectError, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder,
};
use katana_ui_core::{
    molecule::command_chrome::{
        CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
    },
    molecule::selection::ContextMenuEvent,
    text_surface::TextSurfaceEvent,
};
use std::convert::Infallible;

#[derive(Default)]
pub(super) struct Forwarder {
    pub(super) search_events: usize,
    pub(super) search_history: Vec<CommandChromeSearchEvent>,
    pub(super) last_frame: Vec<String>,
    pub(super) text_history: Vec<TextSurfaceEvent>,
    pub(super) toolbar_history: Vec<CommandChromeToolbarEvent>,
    pub(super) floating_history: Vec<FloatingCommandToolbarEvent>,
    pub(super) context_history: Vec<ContextMenuEvent>,
}

impl Forwarder {
    pub(super) fn start_frame(&mut self) {
        self.last_frame.clear();
    }

    pub(super) fn command_activations(&self, action_id: &str) -> (usize, usize) {
        let primary = self
            .toolbar_history
            .iter()
            .filter(|event| is_activation(event, action_id))
            .count();
        let floating = self
            .floating_history
            .iter()
            .filter(|event| {
                matches!(event, FloatingCommandToolbarEvent::Toolbar { event }
                if is_activation(event, action_id))
            })
            .count();
        (primary, floating)
    }
}

fn is_activation(event: &CommandChromeToolbarEvent, expected: &str) -> bool {
    matches!(event, CommandChromeToolbarEvent::CommandActivated { action_id }
        if action_id.as_str() == expected)
}

impl KucRootEventBatchForwarder for Forwarder {
    type Error = katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventBatchDispatchError<Infallible>;

    fn forward_root_event_batch(
        &mut self,
        transport: katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        transport.dispatch_once(self).map(|_| ())
    }
}

impl KucRootEventBatchDispatcher for Forwarder {
    type Error = Infallible;

    fn dispatch_text_events(&mut self, events: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        self.text_history.extend(events.iter().cloned());
        self.last_frame
            .extend(events.into_iter().map(|event| format!("text:{event:?}")));
        Ok(())
    }

    fn dispatch_toolbar_events(
        &mut self,
        events: Vec<CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        self.toolbar_history.extend(events.iter().cloned());
        self.last_frame
            .extend(events.into_iter().map(|event| format!("toolbar:{event:?}")));
        Ok(())
    }

    fn dispatch_floating_events(
        &mut self,
        events: Vec<FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        self.floating_history.extend(events.iter().cloned());
        self.last_frame.extend(
            events
                .into_iter()
                .map(|event| format!("floating:{event:?}")),
        );
        Ok(())
    }

    fn dispatch_search_events(
        &mut self,
        events: Vec<CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        self.search_events += events.len();
        self.search_history.extend(events.iter().cloned());
        self.last_frame
            .extend(events.into_iter().map(|event| format!("search:{event:?}")));
        Ok(())
    }

    fn dispatch_context_menu_events(
        &mut self,
        events: Vec<ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        self.context_history.extend(events.iter().cloned());
        self.last_frame
            .extend(events.into_iter().map(|event| format!("context:{event:?}")));
        Ok(())
    }

    fn consume_opaque_host_effect_batch(
        &mut self,
        effect: KucOpaqueHostEffectBatch,
    ) -> Result<(), KucOpaqueHostEffectError> {
        effect.consume_once()
    }
}
