use super::{DOCUMENT, HEADING, UNDO};
use katana_ui_core::atom::TextArea;
use katana_ui_core::egui::context_menu::{ContextMenuPresentation, ContextMenuPresentationItem};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootEventTransport,
    KucRootEventBatchDispatcher, KucRootEventBatchForwarder, TextCommandSurfaceStyle,
};
use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeSearchEvent, CommandChromeToolbarPresentation,
    FloatingCommandToolbarEvent,
};
use katana_ui_core::molecule::selection::ContextMenuEvent;
use katana_ui_core::render_model::UiStateId;
use katana_ui_core::text_surface::{
    TextSurfaceEvent, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

#[derive(Default)]
pub(super) struct HistoryCommands(pub(super) Vec<String>);

impl KucRootEventBatchForwarder for HistoryCommands {
    type Error = ();

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        transport.dispatch_once(self).map(|_| ()).map_err(|_| ())
    }
}

impl KucRootEventBatchDispatcher for HistoryCommands {
    type Error = ();

    fn dispatch_text_events(&mut self, _: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_toolbar_events(
        &mut self,
        events: Vec<katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        for event in events {
            if let katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent::CommandActivated {
                action_id,
            } = event {
                self.0.push(action_id.as_str().to_owned());
            }
        }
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
        events: Vec<ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        for event in events {
            if let ContextMenuEvent::ItemSelected { command, .. } = event {
                self.0.push(command);
            }
        }
        Ok(())
    }
}

pub(super) fn lease(
    revision: u64,
    body: &str,
    initial_focus: bool,
) -> Result<EguiTextCommandSurfaceHostProjectionLease, String> {
    let mut text = TextSurfacePresentation::from_props(&TextSurfaceProps::new(
        TextArea::new("Document").value(body),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 900, 600),
    ));
    text.accessibility_label = DOCUMENT.to_owned();
    text.selection_start = body.len();
    text.selection_end = 0;
    let mut presentation = EguiTextCommandSurfacePresentation {
        text_state_id: Some(UiStateId::new("kuc-078-document")),
        text,
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    };
    presentation.toolbar = Some(CommandChromeToolbarPresentation {
        actions: vec![CommandChromeAction::new("undo", UNDO)],
        groups: Vec::new(),
        display_mode: Default::default(),
        density: Default::default(),
        overflow_strategy: Default::default(),
    });
    presentation.context_menu = Some(ContextMenuPresentation {
        visible: true,
        items: vec![ContextMenuPresentationItem::action("heading-1", HEADING)],
    });
    if initial_focus {
        presentation.text.focus_request =
            Some(katana_ui_core::text_surface::TextSurfaceFocusRequest::new(
                katana_ui_core::text_surface::TextSurfaceFocusRequestToken::new("initial-focus"),
                true,
            ));
    }
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"kuc-078-shortcut-history-exact",
        presentation,
        TextCommandSurfaceStyle::standard().map_err(|error| format!("style: {error:?}"))?,
    )
    .map_err(|error| format!("presentation token: {error:?}"))?;
    Ok(EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        |_| Ok(None),
    ))
}
