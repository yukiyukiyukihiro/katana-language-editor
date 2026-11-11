use super::TestResult;
use katana_ui_core::{
    egui::text_command_surface::{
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

#[derive(Default)]
pub(super) struct Delivery {
    pub effects: Vec<KucOpaqueHostEffectBatch>,
    pub text: Vec<TextSurfaceEvent>,
}

impl Delivery {
    pub fn consume(&mut self) -> TestResult<usize> {
        let count = self.effects.len();
        for effect in self.effects.drain(..) {
            effect
                .consume_once()
                .map_err(|error| format!("{error:?}"))?;
        }
        Ok(count)
    }
}

impl KucRootEventBatchForwarder for Delivery {
    type Error = String;
    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        transport
            .dispatch_once(self)
            .map(|_| ())
            .map_err(|error| format!("{error:?}"))
    }
}

impl KucRootEventBatchDispatcher for Delivery {
    type Error = Infallible;
    fn dispatch_text_events(&mut self, events: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        self.text.extend(events);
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
        /* WHY: router生成後のowner変更を試すため、実KUC effect個体だけを適用直前まで保留する。 */
        self.effects.push(effect);
        Ok(())
    }
}
