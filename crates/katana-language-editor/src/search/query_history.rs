//! Bounded, UI-independent storage operations for recent query terms.
//!
//! ```
//! use katana_language_editor::search::query_history::QueryHistory;
//! let mut history = QueryHistory::new();
//! history.remember("needle", 3);
//! assert_eq!(history.terms(), &["needle"]);
//! history.remove("needle");
//! history.remember("again", 3);
//! history.clear();
//! assert!(history.terms().is_empty());
//! ```
//!
//! The backing collection is intentionally private:
//!
//! ```compile_fail,E0451
//! use katana_language_editor::search::query_history::QueryHistory;
//! let _ = QueryHistory { terms: Vec::new() };
//! ```
//!
//! ```compile_fail,E0596
//! use katana_language_editor::search::query_history::QueryHistory;
//! let mut history = QueryHistory::new();
//! history.remember("needle", 1);
//! history.terms()[0].push('!');
//! ```

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QueryHistory {
    terms: Vec<String>,
}

impl QueryHistory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn terms(&self) -> &[String] {
        &self.terms
    }

    pub fn remember(&mut self, term: &str, max_items: usize) {
        if term.trim().is_empty() {
            return;
        }
        self.terms.retain(|existing| existing != term);
        self.terms.insert(0, term.to_owned());
        self.terms.truncate(max_items);
    }

    pub fn remove(&mut self, term: &str) {
        self.terms.retain(|existing| existing != term);
    }

    pub fn clear(&mut self) {
        self.terms.clear();
    }
}

#[cfg(test)]
#[path = "query_history/tests.rs"]
mod tests;
