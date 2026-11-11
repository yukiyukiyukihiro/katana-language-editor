use katana_language_editor::editing::ByteSelection;
use kle_storybook_host::DocumentState;

use super::support::Session;

pub(super) fn assert_document(
    session: &Session,
    text: &str,
    selection: (usize, usize),
    revision: u64,
    history: (usize, usize),
    dirty: bool,
) -> Result<(), String> {
    let expected = DocumentState {
        text: text.to_owned(),
        selection: ByteSelection::new(selection.0, selection.1),
        revision,
        read_only: false,
        dirty,
        undo_len: history.0,
        redo_len: history.1,
    };
    let actual = session.state();
    if actual != expected {
        return Err(format!(
            "host state differed: expected={expected:?}, actual={actual:?}; click trace={:?}",
            session.last_click_trace()
        ));
    }
    Ok(())
}
