use katana_ui_core::{atom::TextAreaEvent, text_surface::TextSurfaceEvent};

pub(crate) struct TextLifecycle;

impl TextLifecycle {
    pub(crate) fn is_notification(event: &TextSurfaceEvent) -> bool {
        matches!(
            event,
            TextSurfaceEvent::TextArea(
                TextAreaEvent::Focus
                    | TextAreaEvent::Blur
                    | TextAreaEvent::TextInput(_)
                    | TextAreaEvent::EmojiInput { .. }
                    | TextAreaEvent::ImeComposition(_)
                    | TextAreaEvent::ImeCommit(_)
                    | TextAreaEvent::KeyInput(_)
                    | TextAreaEvent::Resize(_)
                    | TextAreaEvent::InsertNewline
                    | TextAreaEvent::FocusMove
            ) | TextSurfaceEvent::FocusChanged(_)
                | TextSurfaceEvent::CompositionCancelled
                | TextSurfaceEvent::Scrolled { .. }
                | TextSurfaceEvent::FocusRequestAcknowledged(_)
                | TextSurfaceEvent::ContextTargetRequested { .. }
        )
    }
}
