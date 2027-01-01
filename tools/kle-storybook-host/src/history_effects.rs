use crate::host::{HostError, State};
use katana_language_editor::editing::EditingError;

impl State {
    pub(crate) fn undo(&mut self) -> Result<(), HostError> {
        self.move_history(false)
    }

    pub(crate) fn redo(&mut self) -> Result<(), HostError> {
        self.move_history(true)
    }

    fn move_history(&mut self, redo: bool) -> Result<(), HostError> {
        self.check_history_restore()?;
        let (snapshot, restore) = match self.history.move_history(&self.snapshot, redo) {
            Ok(result) => result,
            Err(HostError::Editing(EditingError::EmptyHistory)) => return Ok(()),
            Err(error) => return Err(error),
        };
        self.snapshot = snapshot;
        self.pending_history_restore = restore;
        self.check_history_restore()?;
        self.refresh_search()
    }
}
