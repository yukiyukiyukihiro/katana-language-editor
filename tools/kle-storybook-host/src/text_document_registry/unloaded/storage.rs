use super::{Capture, Fixture, StorageError, TestResult, fs, with_fs};

#[test]
fn mixed_close_retains_original_storage_path_and_pending_body_in_external_host() -> TestResult {
    with_fs(|root| {
        let mut fixture = Fixture::new(root, Some(1))?;
        let before = Capture::new(&fixture.registry);
        fixture.registry.close_all_text();
        before.layout(&fixture.registry, &[], &[], None)?;
        fixture.assert_disk()?;
        let mut storage = fixture.writable.shared().borrow().storage.clone();
        assert_eq!(storage.text(), "disk");
        assert!(storage.has_pending_save());
        storage.flush_save()?;
        assert_eq!(fs::read(&fixture.paths[0])?, b"pending body");
        assert_eq!(storage.text(), "pending body");
        assert!(!storage.has_pending_save());
        assert!(
            fixture
                .writable
                .shared()
                .borrow()
                .storage
                .has_pending_save()
        );
        assert_eq!(fs::read(&fixture.paths[1])?, b"disk");
        assert!(!fixture.paths[2].exists());
        assert_eq!(fs::read(&fixture.paths[3])?, [0xff, 0xfe]);
        assert_eq!(fs::read(&fixture.paths[4])?, b"disk");
        fixture.assert_external()
    })
}

#[test]
fn mixed_reorder_keeps_storage_baseline_and_external_change_error() -> TestResult {
    with_fs(|root| {
        let mut fixture = Fixture::new(root, Some(1))?;
        let before = Capture::new(&fixture.registry);
        super::TextTabGroups::new(vec![]).reorder_document(&mut fixture.registry, 0, 5, None)?;
        before.layout(&fixture.registry, &[1, 2, 3, 4, 0], &[false; 5], Some(0))?;
        fixture.assert_disk()?;
        fs::write(&fixture.paths[0], "external")?;
        let mut storage = fixture.writable.shared().borrow().storage.clone();
        let error = storage
            .flush_save()
            .err()
            .ok_or("external change was overwritten")?;
        let StorageError::ExternalChange { path } = error else {
            return Err("storage baseline/path was changed".into());
        };
        assert_eq!(path, fs::canonicalize(&fixture.paths[0])?);
        assert_eq!(fs::read(&fixture.paths[0])?, b"external");
        assert_eq!(storage.text(), "disk");
        assert!(storage.has_pending_save());
        before.external()
    })
}
