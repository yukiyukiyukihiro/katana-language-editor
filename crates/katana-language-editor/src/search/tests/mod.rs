mod edge;
mod markdown;
mod noop;
mod performance;
mod public_api;
mod regex;
mod replacement;
mod source;

use super::SearchScope;
use crate::editing::{ByteSelection, DocumentSnapshot, EditingError};

fn snapshot(
    text: &str,
    selection: ByteSelection,
    revision: u64,
    read_only: bool,
) -> Result<DocumentSnapshot, EditingError> {
    DocumentSnapshot::new(text, selection, revision, read_only)
}

fn options(scope: SearchScope) -> super::SearchOptions {
    super::SearchOptions {
        scope,
        ..super::SearchOptions::default()
    }
}
