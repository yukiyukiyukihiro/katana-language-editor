#[cfg(test)]
use crate::event_batch::EventBatch;
use crate::{
    host::{HostError, State},
    search_events::SearchEventHandler,
};
use katana_language_editor::editing::{ByteSelection, EditTransaction};
use katana_ui_core::{
    atom::TextAreaEvent,
    molecule::command_chrome::{
        CommandChromeToolbarEvent, CommandChromeToolbarEvent::CommandActivated,
    },
    molecule::toolbar::KeyCombo,
    text_surface::{TextSurfaceEvent, TextSurfaceHistoryOperation},
};
#[cfg(test)]
use std::{cell::RefCell, rc::Rc};

mod commands;
mod navigation;
mod transaction;
pub(crate) use transaction::options::{BatchOptions, ObservationMode};

#[cfg(test)]
mod gutter_tests;

pub(crate) struct HostEffectApplier;

impl HostEffectApplier {
    #[cfg(test)]
    pub(crate) fn apply_batch(
        state: &Rc<RefCell<State>>,
        expected: u64,
        expected_projection: u64,
        batch: EventBatch,
    ) -> Result<(), HostError> {
        Self::apply_bound_batch(state, expected, expected_projection, batch, None)
    }

    fn check_revision(state: &State, expected: u64) -> Result<(), HostError> {
        let actual = state.snapshot().revision();
        if actual == expected {
            Ok(())
        } else {
            Err(HostError::StaleRevision { expected, actual })
        }
    }

    fn check_projection(state: &State, expected: u64) -> Result<(), HostError> {
        if state.latest_projection_revision == expected {
            Ok(())
        } else {
            Err(HostError::StaleProjection)
        }
    }

    pub(crate) fn apply_texts(
        state: &mut State,
        events: Vec<TextSurfaceEvent>,
    ) -> Result<(), HostError> {
        Self::collect_text_events(state, events)?.apply(state)
    }

    fn collect_text_events(
        state: &mut State,
        events: Vec<TextSurfaceEvent>,
    ) -> Result<TextChange, HostError> {
        let mut change = TextChange::default();
        let revision = state.snapshot().revision();
        for event in events {
            if !navigation::apply(state, &event, revision)? {
                change.record(state, event)?;
            }
        }
        Ok(change)
    }

    fn apply_toolbar(
        state: &mut State,
        events: Vec<CommandChromeToolbarEvent>,
    ) -> Result<(), HostError> {
        let mut events = events.into_iter().peekable();
        while let Some(event) = events.next() {
            let search_accelerator = matches!(
                &event,
                CommandChromeToolbarEvent::AcceleratorTriggered { action_id, combo }
                    if action_id.as_str() == "search"
                        && combo == &KeyCombo::command_or_control("f")
            );
            if search_accelerator
                && matches!(events.peek(), Some(CommandActivated { action_id })
                    if action_id.as_str() == "search")
            {
                let _ = events.next();
                SearchEventHandler::toggle(state)?;
            } else {
                Self::apply_toolbar_event(state, event)?;
            }
        }
        Ok(())
    }

    fn apply_toolbar_event(
        state: &mut State,
        event: CommandChromeToolbarEvent,
    ) -> Result<(), HostError> {
        match event {
            CommandActivated { action_id } => Self::apply_command(state, action_id.as_str()),
            CommandChromeToolbarEvent::DropdownItemActivated { action_id, item_id }
                if action_id.as_str() == "code_block" =>
            {
                Self::apply_command(state, item_id.as_str())
            }
            CommandChromeToolbarEvent::DropdownItemActivated { .. } => {
                Err(HostError::UnsupportedEvent)
            }
            CommandChromeToolbarEvent::OverflowOpened
            | CommandChromeToolbarEvent::SplitDropdownOpened { .. }
            | CommandChromeToolbarEvent::DropdownOpened { .. }
            | CommandChromeToolbarEvent::DropdownClosed { .. }
            | CommandChromeToolbarEvent::DropdownFocusChanged { .. }
            | CommandChromeToolbarEvent::AcceleratorTriggered { .. }
            | CommandChromeToolbarEvent::GroupCollapseToggled { .. }
            | CommandChromeToolbarEvent::FocusChanged { .. } => Ok(()),
        }
    }
}

#[derive(Default)]
struct TextChange {
    text: Option<String>,
    selection: Option<ByteSelection>,
}

impl TextChange {
    fn record(&mut self, state: &mut State, event: TextSurfaceEvent) -> Result<(), HostError> {
        match event {
            TextSurfaceEvent::ClipboardRequested {
                operation,
                selection_start,
                selection_end,
            } => {
                std::mem::take(self).apply(state)?;
                state.apply_clipboard(
                    operation,
                    ByteSelection::new(selection_start, selection_end),
                )
            }
            TextSurfaceEvent::HistoryRequested(operation) => {
                std::mem::take(self).apply(state)?;
                match operation {
                    TextSurfaceHistoryOperation::Undo => state.undo(),
                    TextSurfaceHistoryOperation::Redo => state.redo(),
                }
            }
            event => self.record_text(event),
        }
    }

    fn record_text(&mut self, event: TextSurfaceEvent) -> Result<(), HostError> {
        match event {
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(value)) => {
                self.text = Some(value);
                self.selection = None;
            }
            TextSurfaceEvent::SelectionChanged {
                selection_start,
                selection_end,
            } => {
                self.selection = Some(ByteSelection::new(selection_start, selection_end));
            }
            event if crate::text_lifecycle::TextLifecycle::is_notification(&event) => {}
            _ => return Err(HostError::UnsupportedEvent),
        }
        Ok(())
    }

    fn apply(self, state: &mut State) -> Result<(), HostError> {
        match self.text {
            Some(text) => {
                let selection = self.selection.ok_or(HostError::MissingFinalSelection)?;
                let transaction = EditTransaction::new(state.snapshot(), text, selection)?;
                state.apply_transaction(transaction)
            }
            None => match self.selection {
                Some(value) => state.move_selection(value),
                None => Ok(()),
            },
        }
    }
}
