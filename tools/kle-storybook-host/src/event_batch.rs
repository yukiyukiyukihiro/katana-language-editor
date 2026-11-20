use crate::host::State;
use katana_ui_core::{
    egui::text_command_surface::KucRootEventBatchContext,
    molecule::command_chrome::{
        CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
    },
    molecule::selection::ContextMenuEvent,
    text_surface::{TextSurfaceEvent, TextSurfaceHistoryOperation},
};

mod notice;
mod terminal;

pub(crate) struct EventBatch {
    pub(crate) text: Vec<TextSurfaceEvent>,
    pub(crate) toolbar: Vec<CommandChromeToolbarEvent>,
    pub(crate) search: Vec<CommandChromeSearchEvent>,
}

impl EventBatch {
    pub(crate) fn from_context(context: KucRootEventBatchContext) -> Self {
        let mut toolbar = context.toolbar_events().to_vec();
        toolbar.extend(context.floating_events().iter().filter_map(Self::command));
        toolbar.extend(
            context
                .context_menu_events()
                .iter()
                .filter_map(Self::context_command),
        );
        Self {
            text: context.text_events().to_vec(),
            toolbar,
            search: context.search_events().to_vec(),
        }
    }

    fn command(event: &FloatingCommandToolbarEvent) -> Option<CommandChromeToolbarEvent> {
        match event {
            FloatingCommandToolbarEvent::Toolbar { event } => Some(event.clone()),
            FloatingCommandToolbarEvent::Opened { .. }
            | FloatingCommandToolbarEvent::Repositioned { .. }
            | FloatingCommandToolbarEvent::Closed { .. }
            | FloatingCommandToolbarEvent::FocusRetained
            | FloatingCommandToolbarEvent::FocusReturnRequested { .. } => None,
        }
    }

    fn context_command(event: &ContextMenuEvent) -> Option<CommandChromeToolbarEvent> {
        match event {
            ContextMenuEvent::ItemSelected { command, .. } => {
                Some(CommandChromeToolbarEvent::CommandActivated {
                    action_id: command.as_str().into(),
                })
            }
            ContextMenuEvent::Opened { .. }
            | ContextMenuEvent::Closed { .. }
            | ContextMenuEvent::ItemHighlighted { .. }
            | ContextMenuEvent::ItemActivationBlocked { .. }
            | ContextMenuEvent::SubmenuOpened { .. }
            | ContextMenuEvent::SubmenuClosed { .. }
            | ContextMenuEvent::TypeAheadMatched { .. } => None,
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.text.is_empty() && self.toolbar.is_empty() && self.search.is_empty()
    }

    pub(crate) fn isolated_history_operation(&self) -> Option<TextSurfaceHistoryOperation> {
        if !self.search.is_empty() {
            return None;
        }

        let mut operation = None;
        if !self
            .toolbar
            .iter()
            .all(|event| accept_toolbar_history(event, &mut operation))
        {
            return None;
        }
        if !self
            .text
            .iter()
            .all(|event| accept_text_history(event, &mut operation))
        {
            return None;
        }
        operation
    }

    pub(crate) fn has_edit_and_history(&self) -> bool {
        let has_history = self
            .text
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::HistoryRequested(_)))
            || self.toolbar.iter().any(|event| {
                matches!(event, CommandChromeToolbarEvent::CommandActivated { action_id }
                if matches!(action_id.as_str(), "undo" | "redo"))
            });
        if !has_history {
            return false;
        }

        self.text.iter().any(|event| {
            matches!(
                event,
                TextSurfaceEvent::TextArea(katana_ui_core::atom::TextAreaEvent::Change(_))
                    | TextSurfaceEvent::ClipboardRequested { .. }
            )
        }) || self.toolbar.iter().any(|event| match event {
            CommandChromeToolbarEvent::CommandActivated { action_id } => {
                matches!(action_id.as_str(), "format" | "ingest_file")
                    || crate::commands::CommandCatalog::operation(action_id.as_str()).is_some()
            }
            CommandChromeToolbarEvent::DropdownItemActivated { item_id, .. } => {
                crate::commands::CommandCatalog::operation(item_id.as_str()).is_some()
            }
            _ => false,
        })
    }

    pub(crate) fn clears_error(&self, state: &State) -> bool {
        let clears_error = self.toolbar.iter().any(notice::is_notice_clearing_command)
            || notice::has_notice_clearing_text(&self.text)
            || notice::has_notice_clearing_search(&self.search);
        clears_error && !notice::preserves_notice_for_successful_noop(self, state)
    }
}

fn accept_toolbar_history(
    event: &CommandChromeToolbarEvent,
    operation: &mut Option<TextSurfaceHistoryOperation>,
) -> bool {
    let requested = match event {
        CommandChromeToolbarEvent::CommandActivated { action_id } => match action_id.as_str() {
            "undo" => TextSurfaceHistoryOperation::Undo,
            "redo" => TextSurfaceHistoryOperation::Redo,
            _ => return false,
        },
        CommandChromeToolbarEvent::DropdownClosed { .. }
        | CommandChromeToolbarEvent::DropdownFocusChanged { .. }
        | CommandChromeToolbarEvent::FocusChanged { .. } => return true,
        _ => return false,
    };
    operation.replace(requested).is_none()
}

fn accept_text_history(
    event: &TextSurfaceEvent,
    operation: &mut Option<TextSurfaceHistoryOperation>,
) -> bool {
    match event {
        TextSurfaceEvent::HistoryRequested(requested) => {
            if operation.replace(*requested).is_some() {
                return false;
            }
        }
        TextSurfaceEvent::FocusChanged(_)
        | TextSurfaceEvent::Scrolled { .. }
        | TextSurfaceEvent::ScrollRequestAcknowledged(_)
        | TextSurfaceEvent::ScrollRequestRejected { .. }
        | TextSurfaceEvent::FocusRequestAcknowledged(_) => {}
        _ => return false,
    }
    true
}

#[cfg(test)]
pub(crate) mod clipboard_context_test_support {
    use super::{CommandChromeToolbarEvent, ContextMenuEvent, EventBatch};

    pub(crate) fn selected_item(command: &str) -> EventBatch {
        let event = ContextMenuEvent::ItemSelected {
            path: vec![0],
            command: command.into(),
        };
        let toolbar: Vec<_> = EventBatch::context_command(&event).into_iter().collect();
        assert_eq!(
            toolbar,
            vec![CommandChromeToolbarEvent::CommandActivated {
                action_id: command.into(),
            }]
        );
        EventBatch {
            text: Vec::new(),
            toolbar,
            search: Vec::new(),
        }
    }
}

#[cfg(test)]
#[path = "event_batch/tests.rs"]
mod tests;
