use super::state::dispatch;
use super::{SavedRegistry, assert_raw_paths, value};
use crate::text_document_registry::tests::explicit_text;
use crate::text_document_registry::tests::{TestResult, with_fs, write};
use crate::{TextDocumentRegistry, TextTabGroups};
use std::{fs, path::Path};

#[test]
fn parent_alias_is_not_path_equal_and_removal_uses_only_lossy_strings() -> TestResult {
    with_fs(|root| {
        for create in [false, true] {
            check_parent(root, create)?;
        }
        Ok(())
    })
}

fn check_parent(root: &Path, create: bool) -> TestResult {
    let plain = write(root, "a", b"bytes")?;
    fs::create_dir_all(root.join("child"))?;
    let parent = root.join("child").join("..").join("a");
    assert_ne!(plain, parent);
    assert_eq!(fs::canonicalize(&plain)?, fs::canonicalize(&parent)?);
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(&plain, false)?;
    registry.records[0].is_pinned = true;
    let saved = SavedRegistry::capture(&registry)?;
    let p = plain.to_string_lossy();
    let alias = parent.to_string_lossy();
    let mut groups =
        TextTabGroups::new(vec![value("other", "n", "c", true, &[&p, &alias, &alias])]);
    let result = dispatch(
        &mut groups,
        &mut registry,
        vec![parent.clone(), parent.clone()],
        create,
    );
    assert_raw_paths(&result, &[parent.clone(), parent]);
    assert_eq!(groups.groups()[0], value("other", "n", "c", true, &[&p]));
    saved.assert_preserved(&registry, &[true])?;
    assert_eq!(fs::read(plain)?, b"bytes");
    Ok(())
}

#[cfg(unix)]
#[test]
fn lossy_collisions_remove_all_strings_but_keep_other_raw_path_pinned() -> TestResult {
    with_fs(|root| {
        for create in [false, true] {
            check_lossy(root, create)?;
        }
        Ok(())
    })
}

#[cfg(unix)]
fn check_lossy(root: &Path, create: bool) -> TestResult {
    let (a, b) = collision_paths(root);
    let mut registry = collision_registry(root, &a, &b)?;
    let saved = SavedRegistry::capture(&registry)?;
    let lossy = a.to_string_lossy();
    let mut groups = TextTabGroups::new(vec![value(
        "other",
        "n",
        "c",
        true,
        &[&lossy, "keep", &lossy],
    )]);
    let result = dispatch(
        &mut groups,
        &mut registry,
        vec![b.clone(), b.clone()],
        create,
    );
    assert_raw_paths(&result, &[b.clone(), b.clone()]);
    assert_eq!(
        groups.groups()[0],
        value("other", "n", "c", true, &["keep"])
    );
    saved.assert_preserved(&registry, &[true])?;
    assert_eq!(fs::read(root.join("loaded-a"))?, b"a");
    assert_eq!(fs::read(root.join("unopened-b"))?, b"b");
    Ok(())
}

#[cfg(unix)]
fn collision_paths(root: &Path) -> (std::path::PathBuf, std::path::PathBuf) {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    let a = root.join(OsString::from_vec(b"n-\xff".to_vec()));
    let b = root.join(OsString::from_vec(b"n-\xfe".to_vec()));
    assert_ne!(a, b);
    assert_eq!(a.to_string_lossy(), b.to_string_lossy());
    (a, b)
}

#[cfg(unix)]
fn collision_registry(root: &Path, a: &Path, b: &Path) -> TestResult<TextDocumentRegistry> {
    use crate::text_document_registry::tests::{edit, history};
    use katana_language_editor::editing::ByteSelection;
    let storage = write(root, "loaded-a", b"a")?;
    write(root, "unopened-b", b"b")?;
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(&storage, false)?;
    let host = explicit_text(&registry.records[0])?;
    edit(host, "first", ByteSelection::new(5, 2))?;
    edit(host, "second", ByteSelection::new(4, 1))?;
    history(host, false)?;
    assert_eq!((host.state().undo_len, host.state().redo_len), (1, 1));
    *host.effect_error_slot().borrow_mut() = Some("raw-a-effect".into());
    registry.records[0].raw_path = a.to_path_buf();
    registry.records[0].is_pinned = true;
    registry.recently_closed = [(b.to_path_buf(), true), (b.to_path_buf(), false)].into();
    Ok(registry)
}
