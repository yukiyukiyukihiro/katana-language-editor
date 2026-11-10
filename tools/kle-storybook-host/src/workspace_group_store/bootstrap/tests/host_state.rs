use crate::DocumentState;
use katana_language_editor::editing::ByteSelection;

const BETA_BYTES: usize = 5;

pub(super) fn assert_beta(state: DocumentState) {
    assert_eq!(
        state,
        DocumentState {
            text: "beta\n".into(),
            selection: ByteSelection::new(BETA_BYTES, BETA_BYTES),
            revision: 1,
            read_only: true,
            dirty: false,
            undo_len: 0,
            redo_len: 0,
        }
    );
}
