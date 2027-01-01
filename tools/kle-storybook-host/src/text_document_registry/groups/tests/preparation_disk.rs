use super::state::dispatch;
use super::{SavedRegistry, assert_raw_paths, value};
use crate::text_document_registry::tests::{TestResult, with_fs, write};
use crate::{TextDocumentRegistry, TextTabGroups};
use std::{fs, path::Path};

#[test]
fn deleted_or_external_modified_loaded_paths_never_reopen_and_disk_is_untouched() -> TestResult {
    with_fs(|root| {
        for create in [false, true] {
            for deleted in [false, true] {
                check_disk(root, create, deleted)?;
            }
        }
        Ok(())
    })
}

fn check_disk(root: &Path, create: bool, deleted: bool) -> TestResult {
    let a = write(root, "loaded", b"original")?;
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(&a, false)?;
    registry.records[0].is_pinned = true;
    if deleted {
        fs::remove_file(&a)?;
    } else {
        fs::write(&a, b"external")?;
    }
    let saved = SavedRegistry::capture(&registry)?;
    let x = root.join("actually-missing");
    assert!(!x.try_exists()?);
    let mut groups = TextTabGroups::new(vec![value("g", "g", "c", true, &[])]);
    let members = vec![a, x.clone(), x.clone()];
    let to_open = dispatch(&mut groups, &mut registry, members, create);
    assert_raw_paths(&to_open, &[x.clone(), x.clone()]);
    saved.assert_preserved(&registry, &[false])?;
    assert!(!x.try_exists()?);
    let path = &registry.records[0].raw_path;
    if deleted {
        assert!(!path.try_exists()?);
    } else {
        assert_eq!(fs::read(path)?, b"external");
    }
    Ok(())
}

#[test]
fn empty_registry_returns_all_inputs_raw_with_duplicates_without_loading() -> TestResult {
    with_fs(|root| {
        for create in [false, true] {
            let existing = write(root, "exists", b"disk")?;
            let missing = root.join("missing");
            let dot = root.join(".").join("exists");
            let members = vec![
                existing.clone(),
                dot.clone(),
                missing.clone(),
                missing.clone(),
            ];
            let mut registry = TextDocumentRegistry::new();
            let saved = SavedRegistry::capture(&registry)?;
            let mut groups = TextTabGroups::new(vec![]);
            let result = dispatch(&mut groups, &mut registry, members, create);
            assert_raw_paths(
                &result,
                &[existing.clone(), dot, missing.clone(), missing.clone()],
            );
            saved.assert_preserved(&registry, &[])?;
            assert_eq!(fs::read(existing)?, b"disk");
            assert!(!missing.try_exists()?);
        }
        Ok(())
    })
}
