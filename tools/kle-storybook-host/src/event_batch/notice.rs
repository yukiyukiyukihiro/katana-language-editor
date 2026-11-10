use super::EventBatch;
use crate::{commands::CommandCatalog, host::State};
use katana_ui_core::atom::TextAreaEvent;
use katana_ui_core::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent,
};
use katana_ui_core::molecule::structured::SearchControlStripEvent;
use katana_ui_core::text_surface::TextSurfaceEvent;

pub(super) fn has_notice_clearing_text(events: &[TextSurfaceEvent]) -> bool {
    events.iter().any(|event| {
        matches!(
            event,
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(_))
                | TextSurfaceEvent::HistoryRequested(_)
                | TextSurfaceEvent::ClipboardRequested { .. }
        )
    })
}

pub(super) fn preserves_notice_for_successful_noop(batch: &EventBatch, state: &State) -> bool {
    let has_noop = batch
        .toolbar
        .iter()
        .any(|event| is_successful_noop_command(event, state));
    has_noop
        && !has_notice_clearing_text(&batch.text)
        && batch.toolbar.iter().all(|event| {
            !is_notice_clearing_command(event) || is_successful_noop_command(event, state)
        })
        && !has_notice_clearing_search(&batch.search)
}

fn is_successful_noop_command(event: &CommandChromeToolbarEvent, state: &State) -> bool {
    match event {
        CommandChromeToolbarEvent::CommandActivated { action_id }
            if action_id.as_str() == "save" =>
        {
            state.storage.can_save() && !state.is_dirty()
        }
        CommandChromeToolbarEvent::CommandActivated { action_id } => {
            state.snapshot.is_read_only() && CommandCatalog::operation(action_id.as_str()).is_some()
        }
        CommandChromeToolbarEvent::DropdownItemActivated { action_id, item_id }
            if action_id.as_str() == "code_block" =>
        {
            state.snapshot.is_read_only() && CommandCatalog::operation(item_id.as_str()).is_some()
        }
        _ => false,
    }
}

pub(super) fn is_notice_clearing_command(event: &CommandChromeToolbarEvent) -> bool {
    matches!(
        event,
        CommandChromeToolbarEvent::CommandActivated { .. }
            | CommandChromeToolbarEvent::DropdownItemActivated { .. }
    )
}

pub(super) fn has_notice_clearing_search(events: &[CommandChromeSearchEvent]) -> bool {
    events.iter().any(|event| {
        matches!(
            event,
            CommandChromeSearchEvent::Strip {
                event: SearchControlStripEvent::SearchNavigationRequested { .. }
            }
        )
    })
}
