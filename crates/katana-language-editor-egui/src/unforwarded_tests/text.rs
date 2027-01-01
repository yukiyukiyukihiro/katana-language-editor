use super::support;
use crate::KucRootBinding;
use katana_ui_core::egui::text_command_surface::{
    KucGlobalActionEvent, KucRootEventBatchDispatcher,
};
use katana_ui_core::text_surface::TextSurfaceEvent;

mod helpers;

struct Source(String);
impl KucRootEventBatchDispatcher for Source {
    type Error = ();
    fn dispatch_text_events(&mut self, events: Vec<TextSurfaceEvent>) -> Result<(), ()> {
        for event in events {
            if let TextSurfaceEvent::TextArea(katana_ui_core::atom::TextAreaEvent::Change(text)) =
                event
            {
                self.0 = text;
            }
        }
        Ok(())
    }
    fn dispatch_global_action_events(&mut self, _: Vec<KucGlobalActionEvent>) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_toolbar_events(
        &mut self,
        _: Vec<katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent>,
    ) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_floating_events(
        &mut self,
        _: Vec<katana_ui_core::molecule::command_chrome::FloatingCommandToolbarEvent>,
    ) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_search_events(
        &mut self,
        _: Vec<katana_ui_core::molecule::command_chrome::CommandChromeSearchEvent>,
    ) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_context_menu_events(
        &mut self,
        _: Vec<katana_ui_core::molecule::selection::ContextMenuEvent>,
    ) -> Result<(), ()> {
        Ok(())
    }
}

#[test]
fn text_is_not_delivered_inside_context() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = KucRootBinding::new(support::lease(1)?).map_err(|e| format!("root: {e:?}"))?;
    let mut source = Source("editable".to_owned());
    helpers::focus_text_input(&context, &mut root)?;
    let pending = helpers::draw_text_input_inside_context(&context, &mut root, &source)?;
    helpers::forward_text_input(&mut root, pending, &mut source)?;
    Ok(())
}
