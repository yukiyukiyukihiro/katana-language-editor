//! UI- and filesystem-independent search over workspace document text.
//!
//! ```
//! use katana_language_editor::search::workspace_content::{
//!     WorkspaceContentOptions, WorkspaceContentQuery,
//! };
//! assert_eq!(WorkspaceContentOptions::default(), WorkspaceContentOptions::new());
//! const OPTIONS: WorkspaceContentOptions = WorkspaceContentOptions::new()
//!     .with_case_sensitive(true)
//!     .with_whole_word(true)
//!     .with_regex(false);
//! let query = WorkspaceContentQuery::compile("needle", OPTIONS)?;
//! let matches = query.search_text("needle", 10);
//! assert_eq!(matches.len(), 1);
//! assert_eq!(matches[0].line_index, 0);
//! assert_eq!(matches[0].byte_range, 0..6);
//! assert_eq!(matches[0].snippet, "needle");
//! # Ok::<(), katana_language_editor::search::SearchError>(())
//! ```
//!
//! Options must be constructed through the public API:
//!
//! ```compile_fail,E0639
//! use katana_language_editor::search::workspace_content::WorkspaceContentOptions;
//! let _ = WorkspaceContentOptions {
//!     case_sensitive: false,
//!     whole_word: false,
//!     regex: false,
//! };
//! ```
//!
//! Match DTOs are produced by the query, not external struct literals:
//!
//! ```compile_fail,E0639
//! use katana_language_editor::search::workspace_content::WorkspaceContentMatch;
//! let _ = WorkspaceContentMatch {
//!     line_index: 0,
//!     byte_range: 0..6,
//!     snippet: "needle".to_owned(),
//! };
//! ```
//!
//! External destructuring must also leave room for future fields:
//!
//! ```compile_fail,E0638
//! use katana_language_editor::search::workspace_content::WorkspaceContentMatch;
//! fn inspect(found: WorkspaceContentMatch) {
//!     let WorkspaceContentMatch { line_index, byte_range, snippet } = found;
//! }
//! ```

mod query;
mod types;

#[cfg(test)]
mod tests;

pub use query::WorkspaceContentQuery;
pub use types::{WorkspaceContentMatch, WorkspaceContentOptions};
