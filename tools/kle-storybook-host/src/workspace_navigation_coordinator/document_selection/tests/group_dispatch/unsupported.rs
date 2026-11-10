use super::{DocumentSelectionOutcome, TestResult, expected, helpers, saved, stages, with_fixture};
use crate::WorkspaceUnsupportedKind;
use std::{fs, path::PathBuf};

#[test]
fn d28_existing_image_binary_and_virtual_new_unsupported_first_still_enqueue_rest() -> TestResult {
    for (name, kind) in [
        ("image.png", WorkspaceUnsupportedKind::Image),
        ("binary.pdf", WorkspaceUnsupportedKind::BinaryDocument),
        ("Katana://new", WorkspaceUnsupportedKind::VirtualPath),
    ] {
        with_fixture(|f| unsupported_first(f, name, kind))?;
    }
    Ok(())
}

fn unsupported_first(
    f: &mut super::BFixture,
    name: &str,
    kind: WorkspaceUnsupportedKind,
) -> TestResult {
    let old = f.seed_active()?;
    let path = if kind == WorkspaceUnsupportedKind::VirtualPath {
        PathBuf::from(name)
    } else {
        f.write(name, &[255])?
    };
    let tail = f.path("tail.md");
    let add = f.c_add("unknown", vec![path.clone(), tail.clone()], false);
    stages::success(&add.save_before_open?);
    let first = add.first.ok_or("first")?;
    assert!(
        matches!(first.outcome, DocumentSelectionOutcome::Unsupported(actual) if actual == kind)
    );
    assert!(first.append_save.is_none());
    assert!(first.unavailable.is_empty());
    assert_eq!(helpers::pending(f), vec![tail.clone()]);
    assert_eq!(f.nav.active_path(), Some(old.as_path()));
    stages::success(&saved(f.c_poll(false).selection.ok_or("poll")?)?);
    after_poll(f, old, tail, &path)?;
    if kind != WorkspaceUnsupportedKind::VirtualPath {
        assert_eq!(fs::read(path)?, [255]);
    }
    Ok(())
}

fn after_poll(
    f: &super::BFixture,
    old: PathBuf,
    tail: PathBuf,
    first: &std::path::Path,
) -> TestResult {
    helpers::all(
        f,
        &[(old, false), (tail, false)],
        Some(0),
        &expected::ancestors(first),
    )
}
