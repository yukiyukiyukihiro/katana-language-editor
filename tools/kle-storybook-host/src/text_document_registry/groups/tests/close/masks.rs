use super::super::support::{assert_layout, assert_queue, capture};
use super::{group_from_paths, open_four};
use crate::TextTabGroups;
use crate::text_document_registry::tests::{TestResult, with_fs};
use std::path::Path;

#[test]
fn noncontiguous_close_crosses_all_pin_masks_and_literal_active_rows() -> TestResult {
    with_fs(|root| {
        for mask in 0u8..16 {
            for (old, new) in [
                (None, Some(1)),
                (Some(0), Some(0)),
                (Some(1), Some(1)),
                (Some(2), Some(1)),
                (Some(3), Some(1)),
                (Some(4), Some(1)),
                (Some(usize::MAX), Some(1)),
            ] {
                check(root, mask, old, new)?;
            }
        }
        Ok(())
    })
}

fn check(root: &Path, mask: u8, old: Option<usize>, new: Option<usize>) -> TestResult {
    let (mut registry, paths) = open_four(root)?;
    let pins = [mask & 1 != 0, mask & 2 != 0, mask & 4 != 0, mask & 8 != 0];
    for (record, pin) in registry.records.iter_mut().zip(pins) {
        record.is_pinned = pin;
    }
    registry.active = old;
    let saved = capture(&registry)?;
    assert_layout(&registry, &saved, &[0, 1, 2, 3], old)?;
    assert_initial(&registry, &paths, pins);
    let mut groups = TextTabGroups::new(vec![group_from_paths(
        "g",
        &[paths[1].clone(), paths[3].clone()],
    )]);
    groups.close_group("g", &mut registry);
    assert_layout(&registry, &saved, &[0, 2], new)?;
    assert_queue(
        &registry,
        &[(paths[1].clone(), pins[1]), (paths[3].clone(), pins[3])],
    );
    assert!(groups.groups().is_empty());
    Ok(())
}

fn assert_initial(
    registry: &crate::TextDocumentRegistry,
    paths: &[std::path::PathBuf],
    pins: [bool; 4],
) {
    assert_eq!(
        registry.paths().map(Path::as_os_str).collect::<Vec<_>>(),
        paths.iter().map(|p| p.as_os_str()).collect::<Vec<_>>()
    );
    assert_eq!(
        registry
            .records
            .iter()
            .map(|r| r.is_pinned)
            .collect::<Vec<_>>(),
        pins
    );
}
