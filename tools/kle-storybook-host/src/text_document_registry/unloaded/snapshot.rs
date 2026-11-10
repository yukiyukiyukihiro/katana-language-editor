use super::{Capture, Fixture, RecordContent, TestResult, TextDocumentRegistry, with_fs};
use crate::text_document_registry::registered_test_hosts::RegisteredHosts;

const LAST_UNLOADED_DOCUMENT_SLOT: usize = 3;

#[test]
fn mixed_snapshot_is_noninvasive_for_empty_active_unloaded_and_invalid_active() -> TestResult {
    with_fs(|root| {
        for active in [None, Some(0), Some(1), Some(2), Some(3), Some(usize::MAX)] {
            let fixture = Fixture::new(root, active)?;
            let before = Capture::new(&fixture.registry);
            for repetition in 0..3 {
                let snapshot = fixture.registry.persistent_snapshot();
                assert_eq!(snapshot.documents.len(), 5, "snapshot repeat {repetition}");
                assert_eq!(snapshot.raw_active_index, active);
                for index in 0..5 {
                    assert_eq!(
                        snapshot.documents[index].raw_path.as_os_str(),
                        fixture.paths[index].as_os_str()
                    );
                    assert!(!snapshot.documents[index].pinned);
                }
                assert_active(&fixture.registry, active)?;
                before.unchanged(&fixture.registry)?;
                fixture.assert_disk()?;
            }
        }
        Ok(())
    })
}

fn assert_active(registry: &TextDocumentRegistry, active: Option<usize>) -> TestResult {
    match active {
        Some(0) => assert!(registry.active_host().is_some()),
        Some(index @ 1..=LAST_UNLOADED_DOCUMENT_SLOT) => {
            assert_eq!(
                registry.active_path(),
                Some(registry.records[index].raw_path.as_path())
            );
            assert!(registry.active_host().is_none());
            assert!(matches!(
                registry.records[index].content,
                RecordContent::Unloaded
            ));
        }
        None | Some(usize::MAX) => {
            assert!(registry.active_path().is_none());
            assert!(registry.active_host().is_none());
        }
        Some(index) => return Err(format!("unexpected active fixture {index}").into()),
    }
    Ok(())
}

#[test]
fn registered_loaded_capture_rejects_unloaded_instead_of_silently_omitting_it() -> TestResult {
    with_fs(|root| {
        let fixture = Fixture::new(root, None)?;
        let before = Capture::new(&fixture.registry);
        let error = RegisteredHosts::capture(&fixture.registry)
            .err()
            .ok_or("strict loaded capture omitted Unloaded")?;
        assert_eq!(
            error.to_string(),
            "loaded fixture contains an Unloaded record"
        );
        before.unchanged(&fixture.registry)?;
        fixture.assert_disk()
    })
}
