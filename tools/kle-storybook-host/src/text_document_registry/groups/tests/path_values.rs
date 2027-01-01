use super::support::{assert_layout, assert_queue, capture};
use super::{
    close::{group_from_paths, open_four},
    group,
};
use crate::TextTabGroups;
use crate::text_document_registry::tests::explicit_text;
use crate::text_document_registry::tests::{TestResult, with_fs};

#[test]
fn remove_and_cleanup_use_strings_not_dot_or_parent_path_equality() -> TestResult {
    with_fs(|root| {
        let (registry, paths) = open_four(root)?;
        let saved = capture(&registry)?;
        let dot = root.join(".").join("a");
        let parent = root.join("child").join("..").join("a");
        assert_eq!(paths[0], dot);
        assert_ne!(paths[0], parent);
        let mut first = group_from_paths(
            "g",
            &[dot.clone(), paths[0].clone(), parent.clone(), dot.clone()],
        );
        let mut groups = TextTabGroups::new(vec![first.clone(), group("empty", &[])]);
        groups.remove_member(&paths[0]);
        first.members = [dot.clone(), parent, dot]
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        assert_eq!(groups.groups(), &[first]);
        groups.cleanup_empty_groups(&registry);
        assert!(groups.groups().is_empty());
        assert_layout(&registry, &saved, &[0, 1, 2, 3], Some(3))?;
        assert_queue(&registry, &[]);
        Ok(())
    })
}

#[cfg(unix)]
#[test]
fn remove_and_cleanup_share_non_utf8_lossy_collisions_without_dedup() -> TestResult {
    use std::{ffi::OsString, fs, os::unix::ffi::OsStringExt};
    with_fs(|root| {
        let a = root.join(OsString::from_vec(b"n-\xff".to_vec()));
        let b = root.join(OsString::from_vec(b"n-\xfe".to_vec()));
        assert_ne!(a, b);
        assert_eq!(a.to_string_lossy(), b.to_string_lossy());
        let registry = non_utf8_registry(root, &a)?;
        let saved = capture(&registry)?;
        let snapshot = group_from_paths("g", &[b.clone(), a.clone(), b.clone()]);
        let mut groups = TextTabGroups::new(vec![snapshot.clone(), group("empty", &[])]);
        groups.cleanup_empty_groups(&registry);
        assert_eq!(groups.groups(), &[snapshot]);
        groups.remove_member(&b);
        assert!(groups.groups().is_empty());
        assert_layout(&registry, &saved, &[0], Some(0))?;
        assert_queue(&registry, &[]);
        assert_eq!(fs::read(root.join("valid-a"))?, b"a");
        assert_eq!(fs::read(root.join("valid-b"))?, b"b");
        Ok(())
    })
}

#[cfg(unix)]
fn non_utf8_registry(
    root: &std::path::Path,
    raw: &std::path::Path,
) -> TestResult<crate::TextDocumentRegistry> {
    use crate::text_document_registry::tests::{edit, history, write};
    use katana_language_editor::editing::ByteSelection;
    let disk = write(root, "valid-a", b"a")?;
    write(root, "valid-b", b"b")?;
    let mut registry = crate::TextDocumentRegistry::new();
    assert_eq!(
        registry.activate_text(&disk, false)?,
        crate::Activation::Opened
    );
    let host = explicit_text(&registry.records[0])?;
    edit(host, "first", ByteSelection::new(0, 0))?;
    edit(host, "second", ByteSelection::new(0, 0))?;
    history(host, false)?;
    assert!(host.state().undo_len > 0 && host.state().redo_len > 0);
    registry.records[0].raw_path = raw.to_path_buf();
    Ok(registry)
}
