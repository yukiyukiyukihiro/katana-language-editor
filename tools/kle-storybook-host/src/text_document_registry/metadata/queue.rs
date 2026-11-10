use super::support::{assert_layout, assert_queue, close_file};
use super::{Checkpoint, LoadedDocuments, TestResult, TextDocumentRegistry, with_fs};
use std::path::Path;

const CLOSES: &[(&str, bool)] = &[
    ("A.md", false),
    ("B.md", true),
    ("A.md", true),
    ("B.md", false),
    ("A.md", false),
    ("B.md", true),
    ("A.md", true),
    ("B.md", false),
    ("A.md", false),
    ("B.md", true),
    ("A.md", true),
    ("B.md", false),
];
const OLDEST_FIRST: &[(&str, bool)] = &[
    ("A.md", true),
    ("B.md", false),
    ("A.md", false),
    ("B.md", true),
    ("A.md", true),
    ("B.md", false),
    ("A.md", false),
    ("B.md", true),
    ("A.md", true),
    ("B.md", false),
];
const NEWEST_FIRST: &[(&str, bool)] = &[
    ("B.md", false),
    ("A.md", true),
    ("B.md", true),
    ("A.md", false),
    ("B.md", false),
    ("A.md", true),
    ("B.md", true),
    ("A.md", false),
    ("B.md", false),
    ("A.md", true),
];

fn fill_overflow(registry: &mut TextDocumentRegistry, root: &Path) -> TestResult {
    for (name, pinned) in CLOSES {
        close_file(registry, root, name, *pinned)?;
        assert!(registry.recently_closed().count() <= 10);
    }
    assert_eq!(registry.open_count(), 0);
    assert_eq!(registry.active_path(), None);
    Ok(())
}

#[test]
fn twelve_closes_keep_last_ten_duplicates_and_pop_newest_with_original_pin() -> TestResult {
    with_fs(|root| {
        let mut registry = TextDocumentRegistry::new();
        fill_overflow(&mut registry, root)?;
        assert_queue(&registry, root, OLDEST_FIRST);
        for (name, pinned) in NEWEST_FIRST {
            assert_eq!(
                registry.pop_recently_closed(),
                Some((root.join(name), *pinned))
            );
        }
        assert_eq!(registry.pop_recently_closed(), None);
        assert_queue(&registry, root, &[]);
        Ok(())
    })
}

#[test]
fn clearing_full_queue_is_repeatable_and_next_close_starts_a_new_history() -> TestResult {
    with_fs(|root| {
        let mut registry = TextDocumentRegistry::default();
        fill_overflow(&mut registry, root)?;
        registry.clear_recently_closed();
        assert_queue(&registry, root, &[]);
        registry.clear_recently_closed();
        assert_eq!(registry.pop_recently_closed(), None);
        close_file(&mut registry, root, "after.md", true)?;
        assert_queue(&registry, root, &[("after.md", true)]);
        Ok(())
    })
}

#[test]
fn pop_and_clear_leave_loaded_pins_rc_dirty_history_and_disk_unchanged() -> TestResult {
    with_fs(|root| {
        let mut loaded = LoadedDocuments::edited(root)?;
        close_file(&mut loaded.registry, root, "old.md", false)?;
        close_file(&mut loaded.registry, root, "new.md", true)?;
        assert_eq!(loaded.registry.toggle_pin(1), Some(true));
        loaded.registry.activate_text(&loaded.first, false)?;
        let before = Checkpoint::capture(&loaded.registry)?;
        assert_eq!(
            loaded.registry.pop_recently_closed(),
            Some((root.join("new.md"), true))
        );
        assert_queue(&loaded.registry, root, &[("old.md", false)]);
        assert_loaded_unchanged(&loaded, &before)?;
        loaded.registry.clear_recently_closed();
        assert_queue(&loaded.registry, root, &[]);
        assert_eq!(loaded.registry.pop_recently_closed(), None);
        assert_loaded_unchanged(&loaded, &before)?;
        super::pin::assert_history_operates(&loaded.first_host)
    })
}

fn assert_loaded_unchanged(loaded: &LoadedDocuments, before: &Checkpoint) -> TestResult {
    let paths = [loaded.first.clone(), loaded.second.clone()];
    assert_layout(&loaded.registry, &paths, &[(1, true), (0, false)], 0);
    before.assert_retained_content(&loaded.registry)
}
