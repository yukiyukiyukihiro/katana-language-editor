use super::TextDocumentRegistry;
use std::path::{Path, PathBuf};

const MAX_RECENTLY_CLOSED: usize = 10;

impl TextDocumentRegistry {
    pub fn recently_closed(&self) -> impl Iterator<Item = (&Path, bool)> {
        self.recently_closed
            .iter()
            .map(|(path, pinned)| (path.as_path(), *pinned))
    }

    pub fn pop_recently_closed(&mut self) -> Option<(PathBuf, bool)> {
        self.recently_closed.pop_back()
    }

    pub fn clear_recently_closed(&mut self) {
        self.recently_closed.clear();
    }

    pub(super) fn push_recently_closed(&mut self, path: PathBuf, pinned: bool) {
        if self.recently_closed.len() >= MAX_RECENTLY_CLOSED {
            self.recently_closed.pop_front();
        }
        self.recently_closed.push_back((path, pinned));
    }
}
