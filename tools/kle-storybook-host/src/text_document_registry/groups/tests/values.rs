use super::support::{assert_layout, assert_queue, capture};
use super::{
    close::{group_from_paths, open_four},
    group,
};
use crate::TextTabGroups;
use crate::text_document_registry::tests::{TestResult, with_fs};
use std::path::Path;

#[test]
fn constructor_and_mutations_compare_every_field_and_keep_input_order() {
    let mut first = group("same", &["z", "x", "x"]);
    first.name = "Demo".into();
    first.color_hex = "invalid".into();
    first.collapsed = true;
    let mut second = group("same", &["second"]);
    second.name = "Demo".into();
    let empty = group("empty", &[]);
    let mut groups = TextTabGroups::new(vec![first.clone(), second.clone(), empty.clone()]);
    assert_eq!(
        groups.groups(),
        &[first.clone(), second.clone(), empty.clone()]
    );
    groups.rename("same", String::new());
    first.name = String::new();
    assert_eq!(
        groups.groups(),
        &[first.clone(), second.clone(), empty.clone()]
    );
    groups.recolor("same", String::new());
    first.color_hex = String::new();
    assert_eq!(
        groups.groups(),
        &[first.clone(), second.clone(), empty.clone()]
    );
    groups.rename("unknown", "ignored".into());
    groups.recolor("unknown", "ignored".into());
    assert_eq!(groups.groups(), &[first, second, empty]);
}

#[test]
fn remove_all_matches_cleans_preexisting_empty_but_ungroup_does_not() -> TestResult {
    with_fs(|root| {
        let (registry, paths) = open_four(root)?;
        let saved = capture(&registry)?;
        let mut first =
            group_from_paths("g", &[paths[0].clone(), paths[1].clone(), paths[0].clone()]);
        let other = group_from_paths("other", &[paths[0].clone(), paths[0].clone()]);
        let empty = group("empty", &[]);
        let mut groups = TextTabGroups::new(vec![first.clone(), other, empty.clone()]);
        groups.remove_member(&paths[0]);
        first.members = vec![paths[1].to_string_lossy().into_owned()];
        assert_eq!(groups.groups(), &[first.clone()]);
        let mut groups = TextTabGroups::new(vec![first.clone(), first, empty.clone()]);
        groups.ungroup("unknown");
        assert_eq!(groups.groups().len(), 3);
        groups.ungroup("g");
        assert_eq!(groups.groups(), &[empty]);
        groups.remove_member(Path::new("absent"));
        assert!(groups.groups().is_empty());
        assert_layout(&registry, &saved, &[0, 1, 2, 3], Some(3))?;
        assert_queue(&registry, &[]);
        Ok(())
    })
}

#[test]
fn cleanup_keeps_all_five_fields_and_surviving_duplicate_order() -> TestResult {
    with_fs(|root| {
        let (mut registry, paths) = open_four(root)?;
        registry.records[1].is_pinned = true;
        registry.active = Some(usize::MAX);
        registry.recently_closed.push_back((paths[0].clone(), true));
        let saved = capture(&registry)?;
        let selected = [
            paths[1].clone(),
            root.join("gone"),
            paths[0].clone(),
            paths[1].clone(),
        ];
        let mut first = group_from_paths("g", &selected);
        first.collapsed = true;
        let second = group_from_paths("g", &paths[2..]);
        let mut groups =
            TextTabGroups::new(vec![first.clone(), group("empty", &[]), second.clone()]);
        groups.cleanup_empty_groups(&registry);
        first.members = [1, 0, 1]
            .iter()
            .map(|slot| paths[*slot].to_string_lossy().into_owned())
            .collect();
        assert_eq!(groups.groups(), &[first, second]);
        assert_layout(&registry, &saved, &[0, 1, 2, 3], Some(usize::MAX))?;
        assert_queue(&registry, &[(paths[0].clone(), true)]);
        clear_and_cleanup(&mut groups, &mut registry);
        Ok(())
    })
}

fn clear_and_cleanup(groups: &mut TextTabGroups, registry: &mut crate::TextDocumentRegistry) {
    registry.records.clear();
    groups.cleanup_empty_groups(registry);
    assert!(groups.groups().is_empty());
}

#[test]
fn demo_check_is_exact_and_shared_display_name_does_not_select_other_id() {
    let first = group("demo", &["a"]);
    let mut second = group("Demo", &["b"]);
    let mut third = group("demo ", &["c"]);
    second.name = first.name.clone();
    third.name = first.name.clone();
    assert!(first.is_demo());
    assert!(!second.is_demo());
    assert!(!third.is_demo());
    let mut groups = TextTabGroups::new(vec![first.clone(), second.clone(), third.clone()]);
    groups.ungroup("demo");
    assert_eq!(groups.groups(), &[second, third]);
}
