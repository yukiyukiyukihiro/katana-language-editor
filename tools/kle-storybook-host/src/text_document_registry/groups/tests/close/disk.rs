use super::super::support::{assert_layout, assert_queue, capture};
use super::{group_from_paths, open_four};
use crate::TextTabGroups;
use crate::text_document_registry::tests::{TestResult, with_fs};
use std::fs;

#[test]
fn close_does_not_touch_deleted_or_external_bytes_on_either_side() -> TestResult {
    with_fs(|root| {
        let (mut registry, paths) = open_four(root)?;
        let saved = capture(&registry)?;
        fs::remove_file(&paths[0])?;
        fs::remove_file(&paths[1])?;
        fs::write(&paths[2], b"external-closed")?;
        fs::write(&paths[3], b"external-retained")?;
        let mut groups = TextTabGroups::new(vec![group_from_paths(
            "g",
            &[paths[0].clone(), paths[2].clone()],
        )]);
        groups.close_group("g", &mut registry);
        assert_layout(&registry, &saved, &[1, 3], Some(1))?;
        assert_queue(
            &registry,
            &[(paths[0].clone(), false), (paths[2].clone(), false)],
        );
        assert!(!paths[0].exists());
        assert!(!paths[1].exists());
        assert_eq!(fs::read(&paths[2])?, b"external-closed");
        assert_eq!(fs::read(&paths[3])?, b"external-retained");
        Ok(())
    })
}
