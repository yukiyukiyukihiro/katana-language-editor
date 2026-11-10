use super::super::support::{assert_layout, assert_queue, capture};
use super::{group_from_paths, open_four};
use crate::text_document_registry::tests::{TestResult, with_fs, write};
use crate::{TextDocumentRegistry, TextTabGroups};
use std::path::{Path, PathBuf};

#[test]
fn all_pin_masks_are_recorded_literally_in_registry_order() -> TestResult {
    with_fs(|root| {
        for mask in 0u8..16 {
            for old in [
                None,
                Some(0),
                Some(1),
                Some(2),
                Some(3),
                Some(4),
                Some(usize::MAX),
            ] {
                check_mask(root, mask, old)?;
            }
        }
        Ok(())
    })
}

fn check_mask(root: &Path, mask: u8, old: Option<usize>) -> TestResult {
    let (mut registry, paths) = open_four(root)?;
    for (slot, record) in registry.records.iter_mut().enumerate() {
        record.is_pinned = mask & (1 << slot) != 0;
    }
    let pins = [mask & 1 != 0, mask & 2 != 0, mask & 4 != 0, mask & 8 != 0];
    assert_initial(&registry, &paths, &pins);
    registry.active = old;
    let saved = capture(&registry)?;
    let mut groups = TextTabGroups::new(vec![group_from_paths("g", &paths)]);
    groups.close_group("g", &mut registry);
    assert_queue(
        &registry,
        &[
            (paths[0].clone(), pins[0]),
            (paths[1].clone(), pins[1]),
            (paths[2].clone(), pins[2]),
            (paths[3].clone(), pins[3]),
        ],
    );
    assert_layout(&registry, &saved, &[], None)?;
    assert!(groups.groups().is_empty());
    Ok(())
}

fn assert_initial(registry: &TextDocumentRegistry, paths: &[PathBuf], pins: &[bool; 4]) {
    assert_eq!(
        registry.paths().collect::<Vec<_>>(),
        paths.iter().map(|p| p.as_path()).collect::<Vec<_>>()
    );
    assert_eq!(
        registry
            .records
            .iter()
            .map(|r| r.is_pinned)
            .collect::<Vec<_>>(),
        *pins
    );
    assert_eq!(registry.active, Some(3));
}

#[test]
fn eight_old_plus_four_evicts_two_not_six_and_keeps_true_pin() -> TestResult {
    with_fs(|root| {
        let mut registry = loaded_twelve(root)?;
        let paths = registry.paths().map(Path::to_path_buf).collect::<Vec<_>>();
        registry.records[10].is_pinned = true;
        registry.records[2].is_pinned = true;
        for _ in 0..8 {
            registry.force_close(registry.open_count() - 1);
        }
        assert_queue(
            &registry,
            &[
                (paths[11].clone(), false),
                (paths[10].clone(), true),
                (paths[9].clone(), false),
                (paths[8].clone(), false),
                (paths[7].clone(), false),
                (paths[6].clone(), false),
                (paths[5].clone(), false),
                (paths[4].clone(), false),
            ],
        );
        let mut groups = TextTabGroups::new(vec![group_from_paths("g", &paths[..4])]);
        groups.close_group("g", &mut registry);
        assert_last_ten(&registry, &paths);
        Ok(())
    })
}

fn assert_last_ten(registry: &TextDocumentRegistry, paths: &[PathBuf]) {
    assert_queue(
        registry,
        &[
            (paths[9].clone(), false),
            (paths[8].clone(), false),
            (paths[7].clone(), false),
            (paths[6].clone(), false),
            (paths[5].clone(), false),
            (paths[4].clone(), false),
            (paths[0].clone(), false),
            (paths[1].clone(), false),
            (paths[2].clone(), true),
            (paths[3].clone(), false),
        ],
    );
    assert_eq!(registry.open_count(), 0);
    assert_eq!(registry.active, None);
}

fn loaded_twelve(root: &Path) -> TestResult<TextDocumentRegistry> {
    let mut registry = TextDocumentRegistry::new();
    for name in ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"] {
        registry.activate_text(&write(root, name, b"x")?, false)?;
    }
    Ok(registry)
}

#[test]
fn one_batch_over_ten_and_existing_duplicates_preserve_order_and_pin() -> TestResult {
    with_fs(|root| {
        let mut registry = loaded_twelve(root)?;
        let paths = registry.paths().map(Path::to_path_buf).collect::<Vec<_>>();
        registry.records[3].is_pinned = true;
        let saved = capture(&registry)?;
        let mut groups = TextTabGroups::new(vec![group_from_paths("g", &paths)]);
        groups.close_group("g", &mut registry);
        assert_queue(
            &registry,
            &[
                (paths[2].clone(), false),
                (paths[3].clone(), true),
                (paths[4].clone(), false),
                (paths[5].clone(), false),
                (paths[6].clone(), false),
                (paths[7].clone(), false),
                (paths[8].clone(), false),
                (paths[9].clone(), false),
                (paths[10].clone(), false),
                (paths[11].clone(), false),
            ],
        );
        assert_layout(&registry, &saved, &[], None)?;
        check_duplicates(root)
    })
}

fn check_duplicates(root: &Path) -> TestResult {
    let (mut registry, paths) = open_four(root)?;
    registry.recently_closed.push_back((paths[1].clone(), true));
    registry
        .recently_closed
        .push_back((paths[1].clone(), false));
    registry.records[1].is_pinned = true;
    let mut groups = TextTabGroups::new(vec![group_from_paths("g", &[paths[1].clone()])]);
    groups.close_group("g", &mut registry);
    assert_queue(
        &registry,
        &[
            (paths[1].clone(), true),
            (paths[1].clone(), false),
            (paths[1].clone(), true),
        ],
    );
    Ok(())
}
