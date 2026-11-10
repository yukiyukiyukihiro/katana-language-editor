use super::group;
use crate::TextTabGroups;
use crate::text_document_registry::tests::{
    Activation, TestResult, TextDocumentRegistry, with_fs, write,
};
use std::path::Path;

#[test]
fn constructor_and_first_match_mutations_preserve_literal_snapshot() {
    let first = group("same", &["x", "x"]);
    let second = group("same", &["y"]);
    let mut groups = TextTabGroups::new(vec![first, second]);
    groups.rename("same", String::new());
    groups.recolor("same", "anything".to_owned());
    assert_eq!(groups.groups()[0].name, "");
    assert_eq!(groups.groups()[0].color_hex, "anything");
    assert_eq!(groups.groups()[0].members, ["x", "x"]);
    assert_eq!(groups.groups()[1], group("same", &["y"]));
    let before_unknown = groups.groups().to_vec();
    groups.rename("missing", "ignored".to_owned());
    groups.recolor("missing", "ignored".to_owned());
    assert_eq!(groups.groups(), before_unknown);
}

#[test]
fn demo_is_only_the_exact_id_and_remove_member_cleans_all_empty_groups() {
    let mut demo = group("demo", &["x", "x"]);
    demo.name = "Demo".to_owned();
    let mut named_demo = group("other", &["x"]);
    named_demo.name = "Demo".to_owned();
    assert!(demo.is_demo());
    assert!(!named_demo.is_demo());
    let mut groups = TextTabGroups::new(vec![demo, named_demo, group("empty", &[])]);
    groups.rename("demo", "renamed".to_owned());
    groups.recolor("demo", "unvalidated".to_owned());
    assert_eq!(groups.groups()[0].name, "renamed");
    assert_eq!(groups.groups()[0].color_hex, "unvalidated");
    groups.remove_member(Path::new("x"));
    assert!(groups.groups().is_empty());
}

#[test]
fn cleanup_uses_open_lossy_strings_and_preserves_surviving_duplicates() -> TestResult {
    with_fs(|root| {
        let path = write(root, "open.md", b"open")?;
        let mut registry = TextDocumentRegistry::new();
        assert_eq!(registry.activate_text(&path, false)?, Activation::Opened);
        let open = path.to_string_lossy().into_owned();
        let mut groups = TextTabGroups::new(vec![group("g", &["gone", &open, &open])]);
        groups.cleanup_empty_groups(&registry);
        assert_eq!(groups.groups()[0].members, [open.as_str(), open.as_str()]);
        assert_eq!(registry.open_count(), 1);
        Ok(())
    })
}

#[test]
fn ungroup_removes_all_duplicate_ids_without_touching_registry() -> TestResult {
    with_fs(|root| {
        let path = write(root, "open.md", b"open")?;
        let mut registry = TextDocumentRegistry::new();
        registry.activate_text(&path, false)?;
        let mut groups = TextTabGroups::new(vec![group("g", &["stale"]), group("g", &[])]);
        groups.ungroup("g");
        assert!(groups.groups().is_empty());
        assert_eq!(registry.open_count(), 1);
        assert_eq!(registry.recently_closed().count(), 0);
        Ok(())
    })
}

#[test]
fn collapse_uses_slot_zero_for_none_preserves_invalid_and_does_not_change_on_expand() -> TestResult
{
    with_fs(|root| {
        let paths = [write(root, "a", b"a")?, write(root, "b", b"b")?];
        let mut registry = TextDocumentRegistry::new();
        for path in &paths {
            registry.activate_text(path, false)?;
        }
        let members = paths[0].to_string_lossy().into_owned();
        let mut groups = TextTabGroups::new(vec![group("g", &[&members])]);
        registry.active = None;
        groups.toggle_collapse("g", &mut registry);
        assert_eq!(registry.active, Some(1));
        groups.toggle_collapse("g", &mut registry);
        assert_eq!(registry.active, Some(1));
        registry.active = Some(usize::MAX);
        groups.toggle_collapse("missing", &mut registry);
        assert_eq!(registry.active, Some(usize::MAX));
        Ok(())
    })
}

#[test]
fn collapse_member_selection_matches_the_literal_active_table() -> TestResult {
    with_fs(|root| {
        let paths = [
            write(root, "a", b"a")?,
            write(root, "b", b"b")?,
            write(root, "c", b"c")?,
            write(root, "d", b"d")?,
        ];
        let mut registry = TextDocumentRegistry::new();
        for path in &paths {
            registry.activate_text(path, false)?;
        }
        let selected = [
            paths[1].to_string_lossy().into_owned(),
            paths[3].to_string_lossy().into_owned(),
        ];
        check_collapse_table(&mut registry, &selected)
    })
}

#[test]
fn collapse_changes_only_first_duplicate_and_unknown_close_is_a_noop() -> TestResult {
    with_fs(|root| {
        let first = write(root, "a", b"a")?;
        let second = write(root, "b", b"b")?;
        let mut registry = TextDocumentRegistry::new();
        registry.activate_text(&first, false)?;
        registry.activate_text(&second, false)?;
        let untouched = group("same", &["stale", "stale"]);
        let mut groups = TextTabGroups::new(vec![
            group("same", &[&first.to_string_lossy()]),
            untouched.clone(),
        ]);
        registry.active = Some(0);
        groups.toggle_collapse("same", &mut registry);
        assert_eq!(groups.groups()[1], untouched);
        let snapshot = groups.groups().to_vec();
        registry.active = Some(usize::MAX);
        groups.close_group("unknown", &mut registry);
        assert_eq!(groups.groups(), snapshot);
        assert_eq!(registry.active, Some(usize::MAX));
        assert_eq!(registry.open_count(), 2);
        assert_eq!(registry.recently_closed().count(), 0);
        Ok(())
    })
}

fn check_collapse_table(registry: &mut TextDocumentRegistry, selected: &[String; 2]) -> TestResult {
    let cases = [
        (None, None),
        (Some(0), Some(0)),
        (Some(1), Some(0)),
        (Some(2), Some(2)),
        (Some(3), Some(0)),
        (Some(4), Some(4)),
        (Some(usize::MAX), Some(usize::MAX)),
    ];
    for (before, expected) in cases {
        let mut groups = TextTabGroups::new(vec![group("g", &[&selected[0], &selected[1]])]);
        registry.active = before;
        groups.toggle_collapse("g", registry);
        assert_eq!(registry.active, expected);
    }
    Ok(())
}
