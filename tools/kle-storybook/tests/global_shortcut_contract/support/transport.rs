use katana_ui_core::{
    egui::text_command_surface::{
        EguiTextCommandSurfaceRootEventBatchDispatchError,
        EguiTextCommandSurfaceRootEventTransport, KucGlobalActionEvent, KucGlobalActionTarget,
        KucOpaqueHostEffectBatch, KucOpaqueHostEffectError, KucRootEventBatchDispatcher,
        KucRootEventBatchForwarder,
    },
    molecule::command_chrome::{
        CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
    },
    molecule::selection::ContextMenuEvent,
    text_surface::TextSurfaceEvent,
};

#[derive(Debug)]
pub enum DispatchError {
    UnexpectedGlobal,
    MissingSave,
    TextBeforeSave,
    Save(KucOpaqueHostEffectError),
}

impl std::fmt::Display for DispatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnexpectedGlobal => f.write_str("unexpected global action"),
            Self::MissingSave => f.write_str("missing save effect"),
            Self::TextBeforeSave => f.write_str("text was dispatched before the save effect"),
            Self::Save(error) => write!(f, "save effect failed: {error:?}"),
        }
    }
}
impl std::error::Error for DispatchError {}

pub struct Dispatch {
    pub target: KucGlobalActionTarget,
    pub save: Option<KucOpaqueHostEffectBatch>,
    pub activations: usize,
    pub text_events: usize,
}

impl Dispatch {
    pub fn forward(
        frame: katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ) -> super::TestResult {
        frame
            .forward_events_once(&mut Self {
                target: KucGlobalActionTarget::from_opaque_bytes(b"unused"),
                save: None,
                activations: 0,
                text_events: 0,
            })
            .map(|_| ())
            .map_err(|e| format!("{e:?}").into())
    }
}

impl KucRootEventBatchForwarder for Dispatch {
    type Error = EguiTextCommandSurfaceRootEventBatchDispatchError<DispatchError>;
    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        transport.dispatch_once(self).map(|_| ())
    }
}
impl KucRootEventBatchDispatcher for Dispatch {
    type Error = DispatchError;
    fn dispatch_global_action_events(
        &mut self,
        events: Vec<KucGlobalActionEvent>,
    ) -> Result<(), Self::Error> {
        for event in events {
            if event.target() != self.target || self.activations != 0 {
                return Err(DispatchError::UnexpectedGlobal);
            }
            self.activations += 1;
            self.save
                .take()
                .ok_or(DispatchError::MissingSave)?
                .consume_once()
                .map_err(DispatchError::Save)?;
        }
        Ok(())
    }
    fn dispatch_text_events(&mut self, events: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        if !events.is_empty() && self.save.is_some() {
            return Err(DispatchError::TextBeforeSave);
        }
        self.text_events += events.len();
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
    fn consume_opaque_host_effect_batch(
        &mut self,
        effect: KucOpaqueHostEffectBatch,
    ) -> Result<(), KucOpaqueHostEffectError> {
        effect.consume_once()
    }
}
