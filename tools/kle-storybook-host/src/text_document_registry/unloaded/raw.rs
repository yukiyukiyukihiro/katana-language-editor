use super::{Capture, Fixture, PathBuf, RecordContent, TestResult, TextDocumentRegistry, with_fs};

const INVALID_FF: u8 = 0xff;
const INVALID_FE: u8 = 0xfe;

#[test]
fn background_append_preserves_empty_active_first_raw_spelling_pin_and_full_existing_content()
-> TestResult {
    with_fs(|root| {
        let mut registry = TextDocumentRegistry::new();
        let missing = root.join("missing.md");
        let dotted = root.join(".").join("missing.md");
        assert_eq!(registry.append_unloaded(&dotted), 0);
        registry.records[0].is_pinned = true;
        let before = Capture::new(&registry);
        assert_eq!(registry.append_unloaded(&missing), 0);
        before.unchanged(&registry)?;
        assert_eq!(registry.records[0].raw_path.as_os_str(), dotted.as_os_str());
        assert!(registry.active.is_none());
        assert!(registry.active_host().is_none());
        assert!(!missing.exists());
        Ok(())
    })
}

#[test]
fn background_existing_text_and_unloaded_are_complete_noops_in_every_active_state() -> TestResult {
    with_fs(|root| {
        for active in [None, Some(0), Some(1), Some(3), Some(usize::MAX)] {
            let mut fixture = Fixture::new(root, active)?;
            let before = Capture::new(&fixture.registry);
            for index in 0..5 {
                assert_eq!(
                    fixture.registry.append_unloaded(&fixture.paths[index]),
                    index
                );
                before.unchanged(&fixture.registry)?;
            }
            fixture.assert_disk()?;
        }
        Ok(())
    })
}

#[test]
fn background_append_missing_directory_invalid_and_virtual_never_builds_a_text_host() -> TestResult
{
    with_fs(append_unreadable)
}

#[cfg(unix)]
#[test]
fn unloaded_raw_non_utf8_dot_and_parent_keys_remain_noninvasive_snapshot_values() -> TestResult {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    with_fs(|root| {
        let raw = root.join(OsString::from_vec(b"raw-\xff.md".to_vec()));
        let parent = root.join("sub").join("..").join("raw.md");
        let mut registry = TextDocumentRegistry::new();
        for (index, path) in [raw.clone(), parent.clone()].iter().enumerate() {
            assert_eq!(registry.append_unloaded(path), index);
        }
        let before = Capture::new(&registry);
        let snapshot = registry.persistent_snapshot();
        assert_eq!(snapshot.documents.len(), 2);
        assert_eq!(snapshot.documents[0].raw_path.as_os_str(), raw.as_os_str());
        assert_eq!(
            snapshot.documents[1].raw_path.as_os_str(),
            parent.as_os_str()
        );
        before.unchanged(&registry)
    })
}

fn append_unreadable(root: &std::path::Path) -> TestResult {
    let mut registry = TextDocumentRegistry::new();
    let directory = root.join("dir.md");
    std::fs::create_dir(&directory)?;
    let invalid = root.join("invalid.md");
    std::fs::write(&invalid, [INVALID_FF, INVALID_FE])?;
    let missing = root.join("no-parent").join("missing.md");
    let paths = [
        missing.clone(),
        directory,
        invalid.clone(),
        PathBuf::from("Katana://Guide"),
    ];
    for (index, path) in paths.iter().enumerate() {
        assert_eq!(registry.append_unloaded(path), index);
        assert!(matches!(
            registry.records[index].content,
            RecordContent::Unloaded
        ));
        assert!(!registry.records[index].is_pinned);
    }
    assert!(registry.active.is_none());
    assert!(registry.active_host().is_none());
    assert_eq!(registry.open_count(), 4);
    assert!(!missing.exists());
    assert_eq!(std::fs::read(invalid)?, [INVALID_FF, INVALID_FE]);
    Ok(())
}
