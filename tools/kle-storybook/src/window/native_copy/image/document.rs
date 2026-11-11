use super::{MARKDOWN, schema::CaseId};
use kle_storybook_host::DocumentState;
use serde::Serialize;

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(super) struct Document {
    text: String,
    anchor: usize,
    focus: usize,
    revision: u64,
    read_only: bool,
    dirty: bool,
    undo_len: usize,
    redo_len: usize,
}

impl From<&DocumentState> for Document {
    fn from(state: &DocumentState) -> Self {
        Self {
            text: state.text.clone(),
            anchor: state.selection.anchor(),
            focus: state.selection.focus(),
            revision: state.revision,
            read_only: state.read_only,
            dirty: state.dirty,
            undo_len: state.undo_len,
            redo_len: state.redo_len,
        }
    }
}

pub(super) fn observe(
    before: &DocumentState,
    after: &DocumentState,
    id: CaseId,
) -> (Document, Document) {
    let before = Document::from(before);
    let after = Document::from(after);
    validate(&before, &after, id);
    (before, after)
}

fn validate(before: &Document, after: &Document, id: CaseId) {
    assert_eq!(before.text, "abc");
    assert_eq!((before.anchor, before.focus), (0, 3));
    assert!(!before.read_only && !before.dirty);
    assert_eq!((before.undo_len, before.redo_len), (0, 0));
    if id != CaseId::Insert {
        assert_eq!(after, before);
        return;
    }
    assert_eq!(after.text, MARKDOWN);
    assert_eq!(
        (after.anchor, after.focus),
        (MARKDOWN.len(), MARKDOWN.len())
    );
    assert_eq!(after.revision, before.revision + 1);
    assert!(!after.read_only && after.dirty);
    assert_eq!((after.undo_len, after.redo_len), (before.undo_len + 1, 0));
}
