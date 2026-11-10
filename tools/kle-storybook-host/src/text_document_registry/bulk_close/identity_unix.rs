use super::support::{Operation, assert_layout, assert_queue, capture, closed_slots, set_pins};
use super::{TestResult, TextDocumentRegistry, edit, history, with_fs, write};
use crate::Activation;
use crate::text_document_registry::tests::explicit_text;
use katana_language_editor::editing::ByteSelection;
use std::{ffi::OsString, fs, os::unix::ffi::OsStringExt, path::Path};

const INVALID_FILENAME_BYTES: [u8; 4] = [0xfc, 0xfd, 0xfe, 0xff];

type Row = (Operation, &'static [usize], usize, &'static [usize]);
const ROWS: &[Row] = &[
    (Operation::Other, &[0, 2], 1, &[1, 3]),
    (Operation::All, &[0, 2], 0, &[1, 3]),
    (Operation::Right, &[0, 1, 2], 2, &[3]),
    (Operation::Left, &[0, 2, 3], 2, &[1]),
];

#[test]
fn non_utf8_paths_keep_exact_bytes_for_survivors_and_queue_in_all_operations() -> TestResult {
    with_fs(|root| {
        for &(operation, kept, active, closed) in ROWS {
            let mut registry = raw_registry(root)?;
            set_pins(&mut registry, 5);
            let before = capture(&registry)?;
            operation.apply(&mut registry, 2);
            assert_layout(&registry, &before, kept, Some(active))?;
            assert_queue(&registry, &closed_slots(&before, closed));
            for byte in INVALID_FILENAME_BYTES {
                assert_eq!(fs::read(root.join(format!("valid-{byte}")))?, b"unchanged");
            }
        }
        Ok(())
    })
}

fn raw_registry(root: &Path) -> TestResult<TextDocumentRegistry> {
    let mut registry = TextDocumentRegistry::new();
    for (slot, byte) in INVALID_FILENAME_BYTES.into_iter().enumerate() {
        let disk = write(root, &format!("valid-{byte}"), b"unchanged")?;
        assert_eq!(registry.activate_text(&disk, false)?, Activation::Opened);
        let host = explicit_text(&registry.records[slot])?;
        edit(host, "first", ByteSelection::new(0, 0))?;
        edit(host, "second", ByteSelection::new(0, 0))?;
        history(host, false)?;
        assert!(host.state().undo_len > 0 && host.state().redo_len > 0);
        registry.records[slot].raw_path = root.join(OsString::from_vec(vec![b'a', byte]));
    }
    Ok(registry)
}
