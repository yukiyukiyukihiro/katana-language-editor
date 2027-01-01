//! UI- and filesystem-independent filename query matching.
//!
//! ```
//! use katana_language_editor::search::filename::{FilenameOptions, FilenameQuery};
//! let query = FilenameQuery::compile("readme", "\\.md$", "draft", FilenameOptions::new());
//! assert!(query.is_match("README.md", "docs/README.md"));
//! assert!(!query.is_match("README.txt", "docs/README.txt"));
//! ```
//!
//! Options use the constructor and builders:
//!
//! ```compile_fail,E0639
//! use katana_language_editor::search::filename::FilenameOptions;
//! let _ = FilenameOptions { case_sensitive: false, whole_word: false, regex: false };
//! ```

mod issue;

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "filename/query_reuse_tests.rs"]
mod query_reuse_tests;

pub use issue::FilenamePatternIssue;

use crate::search::raw_regex::compile_raw_regex;
use regex::Regex;

/// Controls filename query matching.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilenameOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub regex: bool,
}

impl Default for FilenameOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl FilenameOptions {
    pub const fn new() -> Self {
        Self {
            case_sensitive: false,
            whole_word: false,
            regex: false,
        }
    }

    pub const fn with_case_sensitive(mut self, value: bool) -> Self {
        self.case_sensitive = value;
        self
    }

    pub const fn with_whole_word(mut self, value: bool) -> Self {
        self.whole_word = value;
        self
    }

    pub const fn with_regex(mut self, value: bool) -> Self {
        self.regex = value;
        self
    }
}

/// Compiled query and relative-path filters.
#[derive(Debug, Clone)]
pub struct FilenameQuery {
    query: Option<Regex>,
    query_error: Option<regex::Error>,
    include: Vec<Regex>,
    exclude: Vec<Regex>,
    include_issues: Vec<FilenamePatternIssue>,
    exclude_issues: Vec<FilenamePatternIssue>,
}

impl FilenameQuery {
    pub fn compile(query: &str, include: &str, exclude: &str, options: FilenameOptions) -> Self {
        let (include, include_issues) = compile_patterns(include);
        let (exclude, exclude_issues) = compile_patterns(exclude);
        Self {
            query: None,
            query_error: None,
            include,
            exclude,
            include_issues,
            exclude_issues,
        }
        .with_query(query, options)
    }

    pub fn with_query(mut self, query: &str, options: FilenameOptions) -> Self {
        match compile_raw_regex(
            query,
            options.case_sensitive,
            options.whole_word,
            options.regex,
        ) {
            Ok(query) => {
                self.query = query;
                self.query_error = None;
            }
            Err(error) => {
                self.query = None;
                self.query_error = Some(error);
            }
        }
        self
    }

    pub fn is_match(&self, name: &str, relative_path: &str) -> bool {
        if self
            .query
            .as_ref()
            .is_some_and(|query| !query.is_match(name) && !query.is_match(relative_path))
        {
            return false;
        }
        if !self.include.is_empty()
            && !self
                .include
                .iter()
                .any(|pattern| pattern.is_match(relative_path))
        {
            return false;
        }
        !self
            .exclude
            .iter()
            .any(|pattern| pattern.is_match(relative_path))
    }

    pub fn query_error(&self) -> Option<&regex::Error> {
        self.query_error.as_ref()
    }
    pub fn include_issues(&self) -> &[FilenamePatternIssue] {
        &self.include_issues
    }
    pub fn exclude_issues(&self) -> &[FilenamePatternIssue] {
        &self.exclude_issues
    }
    pub fn has_include_patterns(&self) -> bool {
        !self.include.is_empty()
    }
    pub fn has_exclude_patterns(&self) -> bool {
        !self.exclude.is_empty()
    }
}

fn compile_patterns(input: &str) -> (Vec<Regex>, Vec<FilenamePatternIssue>) {
    let mut patterns = Vec::new();
    let mut issues = Vec::new();
    for (index, part) in input.split(',').enumerate() {
        let pattern = part.trim();
        if pattern.is_empty() {
            continue;
        }
        match Regex::new(pattern) {
            Ok(regex) => patterns.push(regex),
            Err(error) => issues.push(FilenamePatternIssue::new(index, pattern, error)),
        }
    }
    (patterns, issues)
}
