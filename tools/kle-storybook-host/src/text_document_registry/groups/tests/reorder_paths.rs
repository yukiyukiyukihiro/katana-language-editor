use super::{
    TestResult, TextDocumentRegistry, TextReorderOutcome, TextTabGroup, TextTabGroups, disk,
    fixture, intent, layout, value, with_fs,
};
use crate::text_document_registry::tests::explicit_text;
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[test]
fn exact_duplicate_path_distinct_rc_selects_first() -> TestResult {
    with_fs(|root| {
        for (from, to, slots, active) in [(2, 0, [2, 0, 1, 3], 1), (0, 0, [0, 1, 2, 3], 0)] {
            let (mut registry, paths) = fixture(root)?;
            registry.records[1].raw_path = registry.records[0].raw_path.clone();
            registry.active = Some(1);
            assert!(!Rc::ptr_eq(
                &explicit_text(&registry.records[0])?.shared(),
                &explicit_text(&registry.records[1])?.shared()
            ));
            let saved = super::super::support::capture(&registry)?;
            TextTabGroups::new(vec![]).reorder_document(&mut registry, from, to, None)?;
            layout(&registry, &saved, &slots, Some(active))?;
            disk(&paths)?;
        }
        Ok(())
    })
}

#[test]
fn equal_dot_duplicate_path_selects_first_not_original_rc() -> TestResult {
    with_fs(|root| {
        for (from, to, slots, active) in [(3, 0, [3, 0, 1, 2], 1), (0, 0, [0, 1, 2, 3], 0)] {
            let (mut registry, paths) = fixture(root)?;
            registry.records[0].raw_path = root.join("a");
            registry.records[1].raw_path = root.join(".").join("a");
            registry.records[2].raw_path = root.join("sub").join("..").join("a");
            assert_eq!(registry.records[0].raw_path, registry.records[1].raw_path);
            assert_ne!(
                registry.records[0].raw_path.as_os_str(),
                registry.records[1].raw_path.as_os_str()
            );
            assert_ne!(registry.records[0].raw_path, registry.records[2].raw_path);
            assert!(!Rc::ptr_eq(
                &explicit_text(&registry.records[0])?.shared(),
                &explicit_text(&registry.records[1])?.shared()
            ));
            registry.active = Some(1);
            check_alias_groups(&mut registry, from, to, &slots, active)?;
            disk(&paths)?;
        }
        Ok(())
    })
}

fn check_alias_groups(
    registry: &mut TextDocumentRegistry,
    from: usize,
    to: usize,
    slots: &[usize],
    active: usize,
) -> TestResult {
    let plain = registry.records[0].raw_path.to_string_lossy().into_owned();
    let dot = registry.records[1].raw_path.to_string_lossy().into_owned();
    let parent = registry.records[2].raw_path.to_string_lossy().into_owned();
    let saved = super::super::support::capture(registry)?;
    let mut groups = TextTabGroups::new(vec![value("g", &[&plain, &dot, &parent])]);
    groups.reorder_document(registry, from, to, None)?;
    layout(registry, &saved, slots, Some(active))?;
    assert_eq!(groups.groups(), [value("g", &[&plain, &dot, &parent])]);
    groups.reorder_document(registry, active, active, intent(Some(None)))?;
    assert_eq!(groups.groups(), [value("g", &[&dot, &parent])]);
    Ok(())
}

#[cfg(unix)]
fn collision_paths() -> (PathBuf, PathBuf) {
    use std::os::unix::ffi::OsStringExt;
    (
        std::ffi::OsString::from_vec(b"/w/a\xff.md".to_vec()).into(),
        std::ffi::OsString::from_vec(b"/w/a\xfe.md".to_vec()).into(),
    )
}

#[cfg(windows)]
fn collision_paths() -> (PathBuf, PathBuf) {
    use std::os::windows::ffi::OsStringExt;
    (
        std::ffi::OsString::from_wide(&[47, 119, 47, 97, 0xd800, 46, 109, 100]).into(),
        std::ffi::OsString::from_wide(&[47, 119, 47, 97, 0xd801, 46, 109, 100]).into(),
    )
}

#[test]
fn raw_lossy_collision_literal_model_and_cleanup() -> TestResult {
    with_fs(|root| {
        for (input, model, clean) in [
            (
                Some(Some("g")),
                vec![value("g", &["X", "/w/a�.md"]), value("h", &["C"])],
                vec![value("g", &["/w/a�.md"]), value("h", &["C"])],
            ),
            (
                Some(None),
                vec![value("g", &["X"]), value("h", &["C"])],
                vec![value("h", &["C"])],
            ),
            (
                None,
                vec![
                    value("g", &["/w/a�.md", "/w/a�.md", "X"]),
                    value("h", &["C", "/w/a�.md"]),
                ],
                vec![
                    value("g", &["/w/a�.md", "/w/a�.md"]),
                    value("h", &["C", "/w/a�.md"]),
                ],
            ),
        ] {
            check_collision(root, input, model, clean)?;
        }
        Ok(())
    })
}

fn check_collision(
    root: &Path,
    input: Option<Option<&str>>,
    model: Vec<TextTabGroup>,
    clean: Vec<TextTabGroup>,
) -> TestResult {
    let (mut registry, paths) = fixture(root)?;
    let (p1, p2) = collision_paths();
    assert_ne!(p1, p2);
    assert_eq!(p1.to_string_lossy(), "/w/a�.md");
    assert_eq!(p2.to_string_lossy(), "/w/a�.md");
    registry.records[0].raw_path = p1;
    registry.records[1].raw_path = p2;
    let saved = super::super::support::capture(&registry)?;
    let mut groups = TextTabGroups::new(vec![
        value("g", &["/w/a�.md", "/w/a�.md", "X"]),
        value("h", &["C", "/w/a�.md"]),
    ]);
    groups.reorder_document(&mut registry, 0, 0, intent(input))?;
    assert_eq!(groups.groups(), model);
    layout(&registry, &saved, &[0, 1, 2, 3], Some(1))?;
    groups.cleanup_empty_groups(&registry);
    assert_eq!(groups.groups(), clean);
    disk(&paths)
}

#[test]
fn cleanup_keeps_collision_when_only_second_raw_path_is_open() -> TestResult {
    with_fs(|root| {
        let (mut registry, paths) = fixture(root)?;
        let (_, p2) = collision_paths();
        registry.records[1].raw_path = p2;
        let mut groups = TextTabGroups::new(vec![
            value("g", &["/w/a�.md", "/w/a�.md", "X"]),
            value("e", &[]),
        ]);
        let saved = super::super::support::capture(&registry)?;
        assert_eq!(
            groups.reorder_document(&mut registry, 4, 0, None)?,
            TextReorderOutcome::InvalidDifferentPositionSkipped
        );
        layout(&registry, &saved, &[0, 1, 2, 3], Some(1))?;
        assert_eq!(
            groups.groups(),
            [value("g", &["/w/a�.md", "/w/a�.md", "X"]), value("e", &[])]
        );
        groups.cleanup_empty_groups(&registry);
        assert_eq!(groups.groups(), [value("g", &["/w/a�.md", "/w/a�.md"])]);
        disk(&paths)
    })
}
