use super::support::{assert_layout, assert_queue, capture};
use super::{
    close::{group_from_paths, open_four},
    group,
};
use crate::text_document_registry::tests::{TestResult, with_fs};
use crate::{TextDocumentRegistry, TextTabGroups};
use std::path::Path;

const OLD: [Option<usize>; 7] = [
    None,
    Some(0),
    Some(1),
    Some(2),
    Some(3),
    Some(4),
    Some(usize::MAX),
];
const NONCONTIGUOUS: [Option<usize>; 7] = [
    None,
    Some(0),
    Some(0),
    Some(2),
    Some(0),
    Some(4),
    Some(usize::MAX),
];
const ALL: [Option<usize>; 7] = [None, None, None, None, None, Some(4), Some(usize::MAX)];
const SLOT_ZERO: [Option<usize>; 7] = [
    Some(1),
    Some(1),
    Some(1),
    Some(2),
    Some(3),
    Some(4),
    Some(usize::MAX),
];

#[test]
fn all_collapse_expand_and_unknown_active_rows_are_literal() -> TestResult {
    with_fs(|root| {
        for (members, expected) in [
            (vec!["b", "d"], NONCONTIGUOUS),
            (vec!["a", "b", "c", "d"], ALL),
            (vec![], OLD),
            (vec!["x"], OLD),
            (vec!["a"], SLOT_ZERO),
        ] {
            for (old, expected) in OLD.into_iter().zip(expected) {
                check(root, &members, old, expected)?;
            }
        }
        Ok(())
    })
}

fn check(root: &Path, names: &[&str], old: Option<usize>, expected: Option<usize>) -> TestResult {
    let (mut registry, paths) = open_four(root)?;
    registry.active = old;
    registry.recently_closed.push_back((paths[0].clone(), true));
    let saved = capture(&registry)?;
    let members = names.iter().map(|name| root.join(name)).collect::<Vec<_>>();
    let first = group_from_paths("g", &members);
    let second = group("g", &["stale", "stale"]);
    let empty = group("empty", &[]);
    let mut groups = TextTabGroups::new(vec![first.clone(), second.clone(), empty.clone()]);
    groups.toggle_collapse("g", &mut registry);
    let mut collapsed = first.clone();
    collapsed.collapsed = true;
    assert_eq!(groups.groups(), &[collapsed, second.clone(), empty.clone()]);
    assert_layout(&registry, &saved, &[0, 1, 2, 3], expected)?;
    check_expand(&mut groups, &mut registry, old);
    assert_eq!(groups.groups(), &[first, second, empty]);
    assert_layout(&registry, &saved, &[0, 1, 2, 3], old)?;
    assert_queue(&registry, &[(paths[0].clone(), true)]);
    Ok(())
}

fn check_expand(
    groups: &mut TextTabGroups,
    registry: &mut TextDocumentRegistry,
    old: Option<usize>,
) {
    registry.active = old;
    groups.toggle_collapse("g", registry);
    let before = groups.groups().to_vec();
    groups.toggle_collapse("unknown", registry);
    assert_eq!(groups.groups(), before);
    assert_eq!(registry.active, old);
}
