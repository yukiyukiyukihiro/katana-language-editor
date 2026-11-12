use super::HostEffectApplier;
use crate::{
    commands::CommandCatalog,
    host::{HostError, State},
    search_events::SearchEventHandler,
};

mod format;

impl HostEffectApplier {
    pub(super) fn apply_command(state: &mut State, id: &str) -> Result<(), HostError> {
        match id {
            "undo" => return state.undo(),
            "redo" => return state.redo(),
            "save" if state.storage.can_save() && !state.is_dirty() => return Ok(()),
            "save" => return state.prepare_save(),
            "format" => return state.prepare_format(),
            "search" => return SearchEventHandler::open(state),
            "ingest_clipboard" => return state.ingest_clipboard_image(),
            "ingest_file" => return state.ingest_selected_image_file(),
            _ => {}
        }
        match CommandCatalog::operation(id) {
            Some(_) if state.snapshot.is_read_only() => Ok(()),
            Some(value) => state.apply_operation(value),
            None => Err(HostError::UnsupportedEvent),
        }
    }
}
