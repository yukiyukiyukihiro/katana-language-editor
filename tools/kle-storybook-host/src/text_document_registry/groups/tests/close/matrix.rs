use super::super::support::{assert_layout, assert_queue, capture};
use super::{group_from_paths, open_four};
use crate::TextTabGroups;
use crate::text_document_registry::tests::{TestResult, with_fs};
use std::path::Path;

#[test]
fn close_group_follows_literal_active_and_queue_table() -> TestResult {
    with_fs(|root| {
        for &(members, old, slots, active, queued) in CASES {
            check(root, members, old, slots, active, queued)?;
        }
        Ok(())
    })
}

type Case = (
    &'static [&'static str],
    Option<usize>,
    &'static [usize],
    Option<usize>,
    &'static [usize],
);

const CASES: &[Case] = &[
    (&[], None, &[0, 1, 2, 3], None, &[]),
    (&[], Some(usize::MAX), &[0, 1, 2, 3], Some(usize::MAX), &[]),
    (&["x"], None, &[0, 1, 2, 3], Some(3), &[]),
    (&["x"], Some(usize::MAX), &[0, 1, 2, 3], Some(3), &[]),
    (&["b", "d"], Some(2), &[0, 2], Some(1), &[1, 3]),
    (&["b", "d"], Some(1), &[0, 2], Some(1), &[1, 3]),
    (&["b", "d"], None, &[0, 2], Some(1), &[1, 3]),
    (&["b", "d"], Some(usize::MAX), &[0, 2], Some(1), &[1, 3]),
    (&["a", "b", "c", "d"], Some(2), &[], None, &[0, 1, 2, 3]),
    (&["b", "b"], Some(0), &[0, 2, 3], Some(0), &[1]),
];

fn check(
    root: &Path,
    members: &[&str],
    old: Option<usize>,
    slots: &[usize],
    active: Option<usize>,
    queued: &[usize],
) -> TestResult {
    let (mut registry, paths) = open_four(root)?;
    registry.active = old;
    let saved = capture(&registry)?;
    let selected = members
        .iter()
        .map(|name| root.join(name))
        .collect::<Vec<_>>();
    let mut groups = TextTabGroups::new(vec![group_from_paths("g", &selected)]);
    groups.close_group("g", &mut registry);
    assert_layout(&registry, &saved, slots, active)?;
    let queue = queued
        .iter()
        .map(|slot| (paths[*slot].clone(), false))
        .collect::<Vec<_>>();
    assert_queue(&registry, &queue);
    assert!(groups.groups().is_empty());
    Ok(())
}

#[test]
fn duplicate_ids_use_first_members_but_remove_every_matching_group() -> TestResult {
    with_fs(|root| {
        for (selected, second, slots, active, queue) in [
            (vec![], root.join("a"), vec![0, 1, 2, 3], Some(3), vec![]),
            (
                vec![root.join("a")],
                root.join("b"),
                vec![1, 2, 3],
                Some(2),
                vec![(root.join("a"), false)],
            ),
        ] {
            let (mut registry, paths) = open_four(root)?;
            let saved = capture(&registry)?;
            let stale = group_from_paths("other", &[paths[0].clone()]);
            let empty = group_from_paths("empty", &[]);
            let mut groups = TextTabGroups::new(vec![
                group_from_paths("g", &selected),
                group_from_paths("g", &[second]),
                stale.clone(),
                empty.clone(),
            ]);
            groups.close_group("g", &mut registry);
            assert_layout(&registry, &saved, &slots, active)?;
            assert_queue(&registry, &queue);
            assert_eq!(groups.groups(), &[stale, empty]);
        }
        Ok(())
    })
}
