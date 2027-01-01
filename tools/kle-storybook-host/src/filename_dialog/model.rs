use crate::filename_search::FilenameSearchState;
use katana_language_editor::search::filename::FilenameOptions;

#[derive(Debug, Default)]
pub struct FilenameDialogSession {
    pub(super) query: String,
    pub(super) include: String,
    pub(super) exclude: String,
    pub(super) options: FilenameOptions,
    pub(super) search: FilenameSearchState,
}

impl FilenameDialogSession {
    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn include(&self) -> &str {
        &self.include
    }

    pub fn exclude(&self) -> &str {
        &self.exclude
    }

    pub fn options(&self) -> FilenameOptions {
        self.options
    }

    pub fn search(&self) -> &FilenameSearchState {
        &self.search
    }
}
