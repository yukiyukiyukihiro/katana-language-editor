/// A malformed include or exclude segment, indexed in the original comma split.
#[derive(Debug, Clone)]
pub struct FilenamePatternIssue {
    index: usize,
    pattern: String,
    error: regex::Error,
}

impl FilenamePatternIssue {
    pub(super) fn new(index: usize, pattern: &str, error: regex::Error) -> Self {
        Self {
            index,
            pattern: pattern.to_owned(),
            error,
        }
    }

    pub fn index(&self) -> usize {
        self.index
    }
    pub fn pattern(&self) -> &str {
        &self.pattern
    }
    pub fn error(&self) -> &regex::Error {
        &self.error
    }
}
