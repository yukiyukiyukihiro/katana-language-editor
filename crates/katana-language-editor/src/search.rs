//! Revision-bound search and replacement for editor documents, plus query-history operations.

mod engine;
pub mod filename;
mod markdown;
pub mod query_history;
mod raw_regex;
mod replacement;
pub mod workspace_content;

#[cfg(test)]
#[path = "search/tests/mod.rs"]
mod tests;

use crate::editing::{DocumentSnapshot, EditingError};
use regex::Regex;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchScope {
    Source,
    MarkdownText,
}

/// Search behavior options.
///
/// ```
/// use katana_language_editor::search::{SearchOptions, SearchScope};
/// let options = SearchOptions::new(SearchScope::Source)
///     .with_case_sensitive(true)
///     .with_whole_word(true)
///     .with_regex(true);
/// assert!(options.case_sensitive && options.whole_word && options.regex);
/// ```
///
/// External callers must use the constructor and builders:
///
/// ```compile_fail
/// use katana_language_editor::search::{SearchOptions, SearchScope};
/// let _ = SearchOptions {
///     case_sensitive: false,
///     whole_word: false,
///     regex: false,
///     scope: SearchScope::Source,
/// };
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub regex: bool,
    pub scope: SearchScope,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self::new(SearchScope::Source)
    }
}

impl SearchOptions {
    pub const fn new(scope: SearchScope) -> Self {
        Self {
            case_sensitive: false,
            whole_word: false,
            regex: false,
            scope,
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

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchMatch {
    pub range: std::ops::Range<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResults {
    text: String,
    revision: u64,
    query: String,
    options: SearchOptions,
    matches: Vec<SearchMatch>,
    segments: Vec<std::ops::Range<usize>>,
}

impl SearchResults {
    pub fn matches(&self) -> &[SearchMatch] {
        &self.matches
    }
    pub fn query(&self) -> &str {
        &self.query
    }
    pub const fn revision(&self) -> u64 {
        self.revision
    }
    pub fn next(&self, current: Option<usize>) -> Result<Option<usize>, SearchError> {
        engine::navigate(self.matches.len(), current, true)
    }
    pub fn previous(&self, current: Option<usize>) -> Result<Option<usize>, SearchError> {
        engine::navigate(self.matches.len(), current, false)
    }
}

pub struct SearchEngine;

impl SearchEngine {
    pub fn search(
        snapshot: &DocumentSnapshot,
        query: &str,
        options: SearchOptions,
    ) -> Result<SearchResults, SearchError> {
        engine::search(snapshot, query, options)
    }
    /// 指定した一致を置換し、変更前の各端点のUnicode scalar位置を保持する。
    ///
    /// 各端点を変更後の文字数へclampして有効なbyte offsetへ変換する。
    /// anchor/focusの順序は保ち、挿入範囲選択や差分位置mappingは行わない。
    /// 本文が同値なら本文・選択・revision・編集履歴は変わらない。
    pub fn replace_current(
        snapshot: &DocumentSnapshot,
        results: &SearchResults,
        index: usize,
        replacement: &str,
    ) -> Result<crate::editing::EditTransaction, SearchError> {
        replacement::replace(snapshot, results, Some(index), replacement)
    }

    /// 全一致を置換し、[`Self::replace_current`]と同じ端点保持を行う。
    ///
    /// 変更前の各Unicode scalar位置を変更後の文字数へclampし、byte offsetへ変換する。
    /// 逆方向選択も保持し、一致なし・同値置換では選択や編集履歴を変えない。
    pub fn replace_all(
        snapshot: &DocumentSnapshot,
        results: &SearchResults,
        replacement: &str,
    ) -> Result<crate::editing::EditTransaction, SearchError> {
        replacement::replace(snapshot, results, None, replacement)
    }
}

#[non_exhaustive]
#[derive(Debug, Error)]
pub enum SearchError {
    #[error(transparent)]
    Editing(#[from] EditingError),
    #[error(transparent)]
    Regex(#[from] regex::Error),
    #[error("search results do not match the current document snapshot")]
    StaleResults,
    #[error("match index {0} is out of bounds")]
    InvalidMatchIndex(usize),
    #[error("selection offset overflow while applying replacements")]
    SelectionOffsetOverflow,
    #[error("search match is not present in its original source segment")]
    InvalidMatchRange,
}

fn build_regex(query: &str, options: SearchOptions) -> Result<Regex, SearchError> {
    let pattern = if options.regex {
        query.to_owned()
    } else {
        regex::escape(query)
    };
    let pattern = if options.whole_word {
        format!(r"\b(?:{pattern})\b")
    } else {
        pattern
    };
    Ok(regex::RegexBuilder::new(&pattern)
        .case_insensitive(!options.case_sensitive)
        .unicode(true)
        .build()?)
}
