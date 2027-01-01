#![cfg(test)]

use super::TestResult;
use katana_ui_core::{
    egui::text_command_surface::{
        EguiTextCommandSurfaceHostRootFrame, EguiTextCommandSurfaceRootEventBatchDispatchError,
        EguiTextCommandSurfaceRootEventTransport, KucOpaqueHostEffectBatch,
        KucOpaqueHostEffectError, KucRootEventBatchDispatcher, KucRootEventBatchForwarder,
    },
    molecule::{
        command_chrome::{
            CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
        },
        selection::ContextMenuEvent,
    },
    text_surface::TextSurfaceEvent,
};
use std::convert::Infallible;

pub(crate) struct Dispatch;

impl Dispatch {
    pub(crate) fn forward(&mut self, frame: EguiTextCommandSurfaceHostRootFrame) -> TestResult {
        frame
            .forward_events_once(self)
            .map(|_| ())
            .map_err(|error| format!("{error:?}").into())
    }
}

impl KucRootEventBatchForwarder for Dispatch {
    type Error = EguiTextCommandSurfaceRootEventBatchDispatchError<Infallible>;
    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        transport.dispatch_once(self).map(|_| ())
    }
}

impl KucRootEventBatchDispatcher for Dispatch {
    type Error = Infallible;
    fn dispatch_text_events(&mut self, _events: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_toolbar_events(
        &mut self,
        _events: Vec<CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_floating_events(
        &mut self,
        _events: Vec<FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_search_events(
        &mut self,
        _events: Vec<CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_context_menu_events(
        &mut self,
        _events: Vec<ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn consume_opaque_host_effect_batch(
        &mut self,
        effect: KucOpaqueHostEffectBatch,
    ) -> Result<(), KucOpaqueHostEffectError> {
        effect.consume_once()
    }
}
