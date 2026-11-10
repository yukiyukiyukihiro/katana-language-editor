#[cfg(unix)]
#[path = "path_references_unix.rs"]
mod unix;

use super::preparation::{SavedRegistry, value};
use crate::text_document_registry::tests::{TestResult, with_fs, write};
use crate::{TextDocumentRegistry, TextTabGroups};
use std::{fs, path::Path};

#[test]
fn replace_all_matches_preserves_duplicates_metadata_registry_and_actual_files() -> TestResult {
    with_fs(check_replacement)
}

fn check_replacement(root: &Path) -> TestResult {
    let previous = write(root, "previous", b"old")?;
    let next = write(root, "next", b"new")?;
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(&previous, false)?;
    registry.activate_text(&next, true)?;
    registry.records[0].is_pinned = true;
    let saved = SavedRegistry::capture(&registry)?;
    let p = previous.to_string_lossy();
    let n = next.to_string_lossy();
    let mut groups = TextTabGroups::new(vec![
        value("g", "first", "raw", true, &[&p, "other", &p]),
        value("g", "second", "", false, &[&p, &p]),
        value("empty", "empty", "c", true, &[]),
    ]);
    groups.replace_member_paths(&previous, &next);
    assert_eq!(
        groups.groups(),
        &[
            value("g", "first", "raw", true, &[&n, "other", &n]),
            value("g", "second", "", false, &[&n, &n]),
            value("empty", "empty", "c", true, &[]),
        ]
    );
    saved.assert_preserved(&registry, &[true, false])?;
    assert_eq!(fs::read(previous)?, b"old");
    assert_eq!(fs::read(next)?, b"new");
    Ok(())
}

#[test]
fn no_match_and_same_path_are_literal_noops_even_with_empty_groups() -> TestResult {
    with_fs(|root| {
        let p = write(root, "a", b"a")?;
        let mut registry = TextDocumentRegistry::new();
        registry.activate_text(&p, false)?;
        let saved = SavedRegistry::capture(&registry)?;
        let s = p.to_string_lossy();
        let expected = vec![
            value("g", "n", "c", true, &[&s, "x", &s]),
            value("empty", "", "", false, &[]),
        ];
        let mut groups = TextTabGroups::new(expected.clone());
        groups.replace_member_paths(&root.join("missing"), &root.join("next"));
        assert_eq!(groups.groups(), expected);
        groups.replace_member_paths(&p, &p);
        assert_eq!(groups.groups(), expected);
        saved.assert_preserved(&registry, &[false])?;
        assert_eq!(fs::read(p)?, b"a");
        assert!(!root.join("missing").try_exists()?);
        assert!(!root.join("next").try_exists()?);
        Ok(())
    })
}

#[test]
fn dot_path_equality_does_not_replace_plain_string_or_parent_alias() -> TestResult {
    with_fs(check_dot)
}

fn check_dot(root: &Path) -> TestResult {
    let plain = write(root, "a", b"a")?;
    let dot = root.join(".").join("a");
    let parent = root.join("child").join("..").join("a");
    let next = root.join("not-created");
    assert_eq!(plain, dot);
    assert_ne!(plain.as_os_str(), dot.as_os_str());
    assert_ne!(plain.to_string_lossy(), dot.to_string_lossy());
    assert_ne!(plain, parent);
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(&plain, false)?;
    let saved = SavedRegistry::capture(&registry)?;
    let (p, d, par, n) = (
        plain.to_string_lossy(),
        dot.to_string_lossy(),
        parent.to_string_lossy(),
        next.to_string_lossy(),
    );
    let mut groups = TextTabGroups::new(vec![value("g", "n", "c", true, &[&p, &d, &par, &d])]);
    groups.replace_member_paths(&dot, &next);
    assert_eq!(
        groups.groups(),
        &[value("g", "n", "c", true, &[&p, &n, &par, &n])]
    );
    saved.assert_preserved(&registry, &[false])?;
    assert_eq!(fs::read(plain)?, b"a");
    assert!(!next.try_exists()?);
    Ok(())
}
