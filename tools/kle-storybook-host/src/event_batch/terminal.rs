use super::{EventBatch, TextSurfaceEvent, TextSurfaceHistoryOperation};
use katana_ui_core::atom::TextAreaEvent;

#[derive(Default)]
struct TerminalEdit {
    changed: bool,
    selected: bool,
    undo: Option<usize>,
}

impl EventBatch {
    pub(crate) fn empty() -> Self {
        Self {
            text: Vec::new(),
            toolbar: Vec::new(),
            search: Vec::new(),
        }
    }

    pub(crate) fn permits_history_observation(&self) -> bool {
        self.toolbar.is_empty()
            && self.search.is_empty()
            && self.text.iter().all(|event| {
                crate::text_lifecycle::TextLifecycle::is_notification(event)
                    || matches!(
                        event,
                        TextSurfaceEvent::TextArea(katana_ui_core::atom::TextAreaEvent::Change(_))
                            | TextSurfaceEvent::SelectionChanged { .. }
                    )
            })
    }

    pub(crate) fn is_notification_only_history_observation(&self) -> bool {
        !self.text.is_empty()
            && self.toolbar.is_empty()
            && self.search.is_empty()
            && self
                .text
                .iter()
                .all(crate::text_lifecycle::TextLifecycle::is_notification)
    }

    pub(crate) fn terminal_undo_index(&self) -> Option<usize> {
        if !self.toolbar.is_empty() || !self.search.is_empty() {
            return None;
        }
        let mut edit = TerminalEdit::default();
        for (index, event) in self.text.iter().enumerate() {
            if !edit.accept(index, event) {
                return None;
            }
        }
        edit.undo
    }
}

impl TerminalEdit {
    fn accept(&mut self, index: usize, event: &TextSurfaceEvent) -> bool {
        match event {
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(_)) if !self.changed => {
                self.changed = true;
            }
            TextSurfaceEvent::SelectionChanged { .. } if self.changed && !self.selected => {
                self.selected = true;
            }
            TextSurfaceEvent::HistoryRequested(TextSurfaceHistoryOperation::Undo)
                if self.selected && self.undo.is_none() =>
            {
                self.undo = Some(index)
            }
            TextSurfaceEvent::Scrolled { .. }
            | TextSurfaceEvent::ScrollRequestAcknowledged(_)
            | TextSurfaceEvent::ScrollRequestRejected { .. }
            | TextSurfaceEvent::FocusRequestAcknowledged(_) => {}
            event
                if self.undo.is_none()
                    && crate::text_lifecycle::TextLifecycle::is_notification(event) => {}
            _ => return false,
        }
        true
    }
}
