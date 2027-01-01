use super::{
    Activation, Capture, Fixture, HostError, Path, RecordContent, StorageError, TestResult,
};
use super::{explicit_text, fs, with_fs};

#[test]
fn unloaded_legacy_success_reuses_slot_pin_raw_path_and_caller_policy() -> TestResult {
    with_fs(|root| {
        for read_only in [false, true] {
            success(root, read_only)?;
        }
        Ok(())
    })
}

fn success(root: &Path, read_only: bool) -> TestResult {
    let mut fixture = Fixture::new(root, Some(0))?;
    let registry = &mut fixture.registry;
    registry.records[1].is_pinned = true;
    let raw = root.join(".").join("b.md");
    registry.records[1].raw_path = raw.clone();
    let before = Capture::new(registry);
    assert_eq!(
        registry.activate_text(&fixture.paths[1], read_only)?,
        Activation::Reused
    );
    assert_eq!(registry.active, Some(1));
    assert_eq!(registry.records[1].raw_path.as_os_str(), raw.as_os_str());
    assert!(registry.records[1].is_pinned);
    assert_eq!(explicit_text(&registry.records[1])?.state().text, "disk");
    assert_eq!(
        explicit_text(&registry.records[1])?.state().read_only,
        read_only
    );
    assert_eq!(registry.open_count(), 5);
    before.materialized(registry, 1)?;
    fixture.assert_disk()
}

#[test]
fn unloaded_legacy_failure_keeps_old_raw_active_payload_order_pin_and_error() -> TestResult {
    with_fs(|root| {
        for active in [None, Some(0), Some(1), Some(usize::MAX)] {
            for slot in [2, 3] {
                failure(root, active, slot)?;
            }
        }
        Ok(())
    })
}

fn failure(root: &Path, active: Option<usize>, slot: usize) -> TestResult {
    let mut fixture = Fixture::new(root, active)?;
    fixture.registry.records[slot].is_pinned = true;
    let before = Capture::new(&fixture.registry);
    let expected = crate::FunctionalEditorHost::with_file(&fixture.paths[slot], true)
        .err()
        .ok_or("bad source unexpectedly loaded")?;
    let actual = fixture
        .registry
        .activate_text(&fixture.paths[slot], true)
        .err()
        .ok_or("legacy load unexpectedly succeeded")?;
    assert_storage_error(&actual, &expected)?;
    before.unchanged(&fixture.registry)?;
    fixture.assert_disk()
}

pub(super) fn assert_storage_error(actual: &HostError, expected: &HostError) -> TestResult {
    let HostError::Storage(StorageError::Io {
        path: actual_path,
        source: actual_source,
    }) = actual
    else {
        return Err("original typed host/storage I/O error missing".into());
    };
    let HostError::Storage(StorageError::Io {
        path: expected_path,
        source: expected_source,
    }) = expected
    else {
        return Err("expected loader error was not storage I/O".into());
    };
    assert_eq!(actual_path.as_os_str(), expected_path.as_os_str());
    super::super::assert_io(actual_source, expected_source);
    Ok(())
}

#[test]
fn unloaded_directory_and_filename_missing_preserve_legacy_contracts() -> TestResult {
    with_fs(|root| {
        let mut fixture = Fixture::new(root, Some(0))?;
        let directory = root.join("directory.md");
        fs::create_dir(&directory)?;
        let slot = fixture.registry.append_unloaded(&directory);
        let before = Capture::new(&fixture.registry);
        let expected = crate::FunctionalEditorHost::with_file(&directory, false)
            .err()
            .ok_or("directory was loaded")?;
        let actual = fixture
            .registry
            .activate_text(&directory, false)
            .err()
            .ok_or("legacy directory load succeeded")?;
        assert_storage_error(&actual, &expected)?;
        assert!(matches!(
            fixture.registry.records[slot].content,
            RecordContent::Unloaded
        ));
        assert_eq!(
            fixture
                .registry
                .activate_filename(&fixture.paths[2], false)?,
            Activation::Missing
        );
        before.unchanged(&fixture.registry)?;
        fixture.assert_disk()
    })
}
