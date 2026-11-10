use super::super::{
    group,
    support::{assert_layout, assert_queue, capture},
};
use super::{group_from_paths, open_four};
use crate::text_document_registry::tests::{TestResult, with_fs};
use crate::{TextDocumentRegistry, TextTabGroups};

#[test]
fn empty_registry_keeps_invalid_on_collapse_and_empty_close_only() {
    for old in [None, Some(0), Some(usize::MAX)] {
        for (members, expected) in [(vec![], old), (vec!["x"], None)] {
            let mut registry = TextDocumentRegistry::new();
            registry.active = old;
            let mut first = group("g", &members);
            let mut groups = TextTabGroups::new(vec![first.clone()]);
            groups.toggle_collapse("g", &mut registry);
            first.collapsed = true;
            assert_eq!(groups.groups(), &[first]);
            assert_eq!(registry.active, old);
            groups.close_group("g", &mut registry);
            assert_eq!(registry.active, expected);
            assert_eq!(registry.open_count(), 0);
            assert_queue(&registry, &[]);
            assert!(groups.groups().is_empty());
        }
    }
}

#[test]
fn unknown_close_and_collapse_keep_entire_registry_queue_and_groups() -> TestResult {
    with_fs(|root| {
        let (mut registry, paths) = open_four(root)?;
        for old in [None, Some(0), Some(3), Some(4), Some(usize::MAX)] {
            registry.active = old;
            registry.recently_closed = [(paths[0].clone(), true)].into();
            let saved = capture(&registry)?;
            let snapshot = vec![group_from_paths("g", &paths), group("empty", &[])];
            let mut groups = TextTabGroups::new(snapshot.clone());
            groups.close_group("unknown", &mut registry);
            groups.toggle_collapse("unknown", &mut registry);
            assert_layout(&registry, &saved, &[0, 1, 2, 3], old)?;
            assert_queue(&registry, &[(paths[0].clone(), true)]);
            assert_eq!(groups.groups(), snapshot);
        }
        Ok(())
    })
}

#[test]
fn empty_members_keep_old_queue_and_active_but_nonintersection_reselects() -> TestResult {
    with_fs(|root| {
        for old in [None, Some(usize::MAX)] {
            for (members, expected) in [(vec![], old), (vec!["missing"], Some(3))] {
                let (mut registry, paths) = open_four(root)?;
                registry.active = old;
                registry.recently_closed.push_back((paths[0].clone(), true));
                let saved = capture(&registry)?;
                let mut groups = TextTabGroups::new(vec![group("g", &members)]);
                groups.close_group("g", &mut registry);
                assert_layout(&registry, &saved, &[0, 1, 2, 3], expected)?;
                assert_queue(&registry, &[(paths[0].clone(), true)]);
                assert!(groups.groups().is_empty());
            }
        }
        Ok(())
    })
}

#[test]
fn demo_id_does_not_block_collapse_or_pinned_close_at_handler_boundary() -> TestResult {
    with_fs(|root| {
        let (mut registry, paths) = open_four(root)?;
        registry.active = Some(1);
        registry.records[1].is_pinned = true;
        let saved = capture(&registry)?;
        let mut demo = group_from_paths("demo", &[paths[1].clone()]);
        let mut groups = TextTabGroups::new(vec![demo.clone()]);
        groups.toggle_collapse("demo", &mut registry);
        demo.collapsed = true;
        assert_eq!(groups.groups(), &[demo]);
        assert_layout(&registry, &saved, &[0, 1, 2, 3], Some(0))?;
        groups.close_group("demo", &mut registry);
        assert_layout(&registry, &saved, &[0, 2, 3], Some(0))?;
        assert_queue(&registry, &[(paths[1].clone(), true)]);
        assert!(groups.groups().is_empty());
        Ok(())
    })
}
