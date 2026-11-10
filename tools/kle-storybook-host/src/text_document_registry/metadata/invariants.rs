use super::super::failures::LoadFailure;
use super::support::close_file;
use super::{
    Activation, Checkpoint, LoadedDocuments, TestResult, active, same_host, with_fs, write,
};
use std::{fs, path::Path};

fn prepared(root: &Path) -> TestResult<LoadedDocuments> {
    let mut loaded = LoadedDocuments::edited(root)?;
    close_file(&mut loaded.registry, root, "closed.md", true)?;
    assert_eq!(loaded.registry.toggle_pin(1), Some(true));
    loaded.registry.activate_text(&loaded.first, false)?;
    assert_eq!(loaded.registry.is_pinned(0), Some(true));
    assert_eq!(loaded.registry.recently_closed().count(), 1);
    Ok(loaded)
}

#[test]
fn invalid_toggle_and_close_preserve_populated_metadata_and_dirty_history() -> TestResult {
    with_fs(|root| {
        let mut loaded = prepared(root)?;
        let before = Checkpoint::capture(&loaded.registry)?;
        for index in [loaded.registry.open_count(), usize::MAX] {
            assert_eq!(loaded.registry.is_pinned(index), None);
            assert_eq!(loaded.registry.toggle_pin(index), None);
            before.assert_unchanged(&loaded.registry)?;
            assert_eq!(loaded.registry.force_close(index), None);
            before.assert_unchanged(&loaded.registry)?;
        }
        Ok(())
    })
}

#[test]
fn failed_load_and_filename_missing_preserve_pins_and_closed_queue() -> TestResult {
    with_fs(|root| {
        let mut loaded = prepared(root)?;
        let before = Checkpoint::capture(&loaded.registry)?;
        let missing = root.join("missing.md");
        assert!(loaded.registry.activate_text(&missing, true).is_err());
        before.assert_unchanged(&loaded.registry)?;
        assert_eq!(
            loaded.registry.activate_filename(&missing, false)?,
            Activation::Missing
        );
        before.assert_unchanged(&loaded.registry)?;
        let invalid = write(root, "invalid.md", &[0xff, 0xfe])?;
        LoadFailure::assert_read(&mut loaded.registry, &invalid)?;
        let directory = root.join("directory");
        fs::create_dir(&directory)?;
        LoadFailure::assert_read(&mut loaded.registry, &directory)?;
        before.assert_unchanged(&loaded.registry)
    })
}

#[test]
fn text_and_filename_reactivation_keep_pins_readonly_and_populated_queue() -> TestResult {
    with_fs(|root| {
        let mut loaded = prepared(root)?;
        let before = Checkpoint::capture(&loaded.registry)?;
        for (path, host) in [
            (&loaded.first, &loaded.first_host),
            (&loaded.second, &loaded.second_host),
        ] {
            for read_only in [false, true] {
                assert_eq!(
                    loaded.registry.activate_text(path, read_only)?,
                    Activation::Reused
                );
                assert!(same_host(active(&loaded.registry)?, host));
                before.assert_documents_unchanged(&loaded.registry)?;
                assert_eq!(
                    loaded.registry.activate_filename(path, read_only)?,
                    Activation::Reused
                );
                assert!(same_host(active(&loaded.registry)?, host));
                before.assert_documents_unchanged(&loaded.registry)?;
            }
        }
        before.assert_retained_content(&loaded.registry)
    })
}
