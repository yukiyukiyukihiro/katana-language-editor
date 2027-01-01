use super::super::support::{assert_layout, assert_queue, capture};
use super::group_from_paths;
use crate::text_document_registry::RecordContent;
use crate::text_document_registry::tests::explicit_text;
use crate::text_document_registry::{
    Record,
    tests::{TestResult, with_fs, write},
};
use crate::{FunctionalEditorHost, TextDocumentRegistry, TextTabGroups};
use std::{fs, path::Path, slice::from_ref};

#[test]
fn dot_member_strings_differ_while_active_uses_first_path_equal_rc() -> TestResult {
    with_fs(|root| {
        let mut registry = dot_registry(root)?;
        let paths = registry.paths().map(Path::to_path_buf).collect::<Vec<_>>();
        let saved = capture(&registry)?;
        let mut first = group_from_paths("g", &paths[..1]);
        let mut groups = TextTabGroups::new(vec![first.clone()]);
        groups.toggle_collapse("g", &mut registry);
        first.collapsed = true;
        assert_eq!(groups.groups(), &[first]);
        assert_layout(&registry, &saved, &[0, 1, 2], Some(1))?;
        assert_queue(&registry, &[]);
        let mut groups = TextTabGroups::new(vec![group_from_paths("g", &paths[2..])]);
        groups.close_group("g", &mut registry);
        assert_layout(&registry, &saved, &[0, 1], Some(0))?;
        assert_queue(&registry, &[(paths[2].clone(), false)]);
        Ok(())
    })
}

fn dot_registry(root: &Path) -> TestResult<TextDocumentRegistry> {
    let plain = write(root, "a", b"a")?;
    let dot = root.join(".").join("a");
    assert_eq!(plain, dot);
    assert_ne!(plain.as_os_str(), dot.as_os_str());
    assert_ne!(plain.to_string_lossy(), dot.to_string_lossy());
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(&plain, false)?;
    registry.records.push(Record::new(
        dot.clone(),
        RecordContent::Text(FunctionalEditorHost::with_file(&dot, false)?),
        true,
    ));
    registry.activate_text(&write(root, "b", b"b")?, false)?;
    registry.active = Some(1);
    Ok(registry)
}

#[test]
fn parent_alias_is_not_path_equal_or_lossy_equal_and_queue_keeps_raw() -> TestResult {
    with_fs(|root| {
        let plain = write(root, "a", b"a")?;
        fs::create_dir(root.join("child"))?;
        let alias = root.join("child").join("..").join("a");
        assert_ne!(plain, alias);
        assert_ne!(plain.to_string_lossy(), alias.to_string_lossy());
        let mut registry = TextDocumentRegistry::new();
        registry.activate_text(&plain, false)?;
        registry.activate_text(&alias, false)?;
        let saved = capture(&registry)?;
        let mut groups = TextTabGroups::new(vec![group_from_paths("g", from_ref(&plain))]);
        groups.close_group("g", &mut registry);
        assert_layout(&registry, &saved, &[1], Some(0))?;
        assert_queue(&registry, &[(plain, false)]);
        let mut groups = TextTabGroups::new(vec![group_from_paths("g", from_ref(&alias))]);
        groups.close_group("g", &mut registry);
        assert_layout(&registry, &saved, &[], None)?;
        assert_queue(&registry, &[(root.join("a"), false), (alias, false)]);
        Ok(())
    })
}

#[cfg(unix)]
#[test]
fn non_utf8_lossy_collision_closes_both_raw_paths_and_retains_both_rcs() -> TestResult {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    with_fs(|root| {
        let a = root.join(OsString::from_vec(b"name-\xff".to_vec()));
        let b = root.join(OsString::from_vec(b"name-\xfe".to_vec()));
        assert_ne!(a, b);
        assert_eq!(a.to_string_lossy(), b.to_string_lossy());
        let mut registry = non_utf8_registry(root, &a, &b)?;
        registry.records[1].is_pinned = true;
        let saved = capture(&registry)?;
        let mut groups = TextTabGroups::new(vec![group_from_paths("g", from_ref(&a))]);
        groups.close_group("g", &mut registry);
        assert_layout(&registry, &saved, &[], None)?;
        assert_queue(&registry, &[(a, false), (b, true)]);
        assert_eq!(fs::read(root.join("valid-first"))?, b"first");
        assert_eq!(fs::read(root.join("valid-second"))?, b"second");
        Ok(())
    })
}

#[cfg(unix)]
fn non_utf8_registry(root: &Path, a: &Path, b: &Path) -> TestResult<TextDocumentRegistry> {
    use crate::text_document_registry::tests::{edit, history};
    use katana_language_editor::editing::ByteSelection;
    let first = write(root, "valid-first", b"first")?;
    let second = write(root, "valid-second", b"second")?;
    let mut registry = TextDocumentRegistry::new();
    assert_eq!(
        registry.activate_text(&first, false)?,
        crate::Activation::Opened
    );
    let host = explicit_text(&registry.records[0])?;
    edit(host, "edited", ByteSelection::new(0, 0))?;
    edit(host, "later", ByteSelection::new(0, 0))?;
    history(host, false)?;
    assert!(host.state().undo_len > 0 && host.state().redo_len > 0);
    registry.records[0].raw_path = a.to_path_buf();
    assert_eq!(
        registry.activate_text(&second, true)?,
        crate::Activation::Opened
    );
    registry.records[1].raw_path = b.to_path_buf();
    Ok(registry)
}
