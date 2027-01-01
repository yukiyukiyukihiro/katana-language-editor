use super::{
    BFixture, DocumentSelectionOutcome, TestResult, expected, helpers, stages, with_fixture,
};
use crate::{WorkspaceUnsupportedKind, text_document_registry::direct_selection::fixture::Records};
use std::path::PathBuf;

#[test]
fn direct_restore_new_unsupported_still_pops_and_final_saves_without_append_or_status() -> TestResult
{
    for (name, kind) in [
        ("new.png", WorkspaceUnsupportedKind::Image),
        ("new.pdf", WorkspaceUnsupportedKind::BinaryDocument),
        ("Katana://new", WorkspaceUnsupportedKind::VirtualPath),
    ] {
        for pin in [false, true] {
            with_fixture(|f| run(f, name, kind, pin))?;
        }
    }
    Ok(())
}

fn run(f: &mut BFixture, name: &str, kind: WorkspaceUnsupportedKind, pin: bool) -> TestResult {
    let old = f.seed_active()?;
    let path = if kind == WorkspaceUnsupportedKind::VirtualPath {
        PathBuf::from(name)
    } else {
        f.write(name, &[255])?
    };
    Records::recent(&mut f.nav.registry, &path, pin);
    let queue = vec![f.path("later.md")];
    f.nav.pending_document_loads.extend(queue.clone());
    let report = f.c_restore(false).ok_or("restore")?;
    assert!(
        matches!(report.selection.outcome, DocumentSelectionOutcome::Unsupported(actual) if actual == kind)
    );
    assert!(report.selection.append_save.is_none());
    assert!(report.selection.unavailable.is_empty());
    stages::success(&report.final_save?);
    assert_eq!(f.nav.open_count(), 1);
    assert_eq!(f.nav.active_path(), Some(old.as_path()));
    assert_eq!(f.nav.scroll_to_line(), Some(37));
    assert_eq!(helpers::pending(f), queue);
    assert!(Records::capture(&f.nav.registry).recent.is_empty());
    helpers::all(f, &[(old, false)], Some(0), &expected::ancestors(&path))
}
