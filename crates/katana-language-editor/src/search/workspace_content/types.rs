/// Matching behavior for workspace text searches.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkspaceContentOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub regex: bool,
}

impl Default for WorkspaceContentOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkspaceContentOptions {
    pub const fn new() -> Self {
        Self {
            case_sensitive: false,
            whole_word: false,
            regex: false,
        }
    }

    pub const fn with_case_sensitive(mut self, case_sensitive: bool) -> Self {
        self.case_sensitive = case_sensitive;
        self
    }

    pub const fn with_whole_word(mut self, whole_word: bool) -> Self {
        self.whole_word = whole_word;
        self
    }

    pub const fn with_regex(mut self, regex: bool) -> Self {
        self.regex = regex;
        self
    }
}

/// A match within one source line.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceContentMatch {
    pub line_index: usize,
    pub byte_range: std::ops::Range<usize>,
    pub snippet: String,
}
