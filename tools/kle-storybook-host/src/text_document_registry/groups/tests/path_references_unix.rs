use super::{SavedRegistry, value};
use crate::text_document_registry::tests::explicit_text;
use crate::text_document_registry::tests::{TestResult, edit, history, with_fs, write};
use crate::{TextDocumentRegistry, TextTabGroups};
use katana_language_editor::editing::ByteSelection;
use std::{ffi::OsString, fs, os::unix::ffi::OsStringExt, path::Path};

#[test]
fn replace_every_lossy_collision_keeps_registry_raw_paths_and_disk_bytes() -> TestResult {
    with_fs(check_lossy)
}

fn check_lossy(root: &Path) -> TestResult {
    let (a, b) = collision_paths(root);
    let next = root.join(OsString::from_vec(b"next-\xfd".to_vec()));
    let registry = collision_registry(root, &a, &b)?;
    let saved = SavedRegistry::capture(&registry)?;
    let (sa, sb, sn) = (
        a.to_string_lossy(),
        b.to_string_lossy(),
        next.to_string_lossy(),
    );
    let mut groups =
        TextTabGroups::new(vec![value("g", "n", "c", true, &[&sa, "other", &sb, &sa])]);
    groups.replace_member_paths(&b, &next);
    assert_eq!(
        groups.groups(),
        &[value("g", "n", "c", true, &[&sn, "other", &sn, &sn])]
    );
    saved.assert_preserved(&registry, &[true, false])?;
    assert_eq!(fs::read(root.join("loaded-a"))?, b"a");
    assert_eq!(fs::read(root.join("loaded-b"))?, b"b");
    let entries = fs::read_dir(root)?.collect::<Result<Vec<_>, _>>()?;
    assert_eq!(entries.len(), 2);
    Ok(())
}

fn collision_paths(root: &Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let a = root.join(OsString::from_vec(b"n-\xff".to_vec()));
    let b = root.join(OsString::from_vec(b"n-\xfe".to_vec()));
    assert_ne!(a, b);
    assert_eq!(a.to_string_lossy(), b.to_string_lossy());
    (a, b)
}

fn collision_registry(root: &Path, a: &Path, b: &Path) -> TestResult<TextDocumentRegistry> {
    let first = write(root, "loaded-a", b"a")?;
    let second = write(root, "loaded-b", b"b")?;
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(&first, false)?;
    registry.activate_text(&second, true)?;
    let host = explicit_text(&registry.records[0])?;
    edit(host, "first", ByteSelection::new(5, 2))?;
    edit(host, "second", ByteSelection::new(4, 1))?;
    history(host, false)?;
    assert_eq!((host.state().undo_len, host.state().redo_len), (1, 1));
    for (slot, record) in registry.records.iter().enumerate() {
        *explicit_text(record)?.effect_error_slot().borrow_mut() =
            Some(format!("raw-effect-{slot}"));
    }
    registry.records[0].raw_path = a.to_path_buf();
    registry.records[1].raw_path = b.to_path_buf();
    registry.records[0].is_pinned = true;
    registry.recently_closed = [(b.to_path_buf(), true), (b.to_path_buf(), false)].into();
    Ok(registry)
}
