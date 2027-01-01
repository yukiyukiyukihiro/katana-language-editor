use super::{BFixture, TestResult, expected, helpers, saved, stages, status, with_fixture};
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use std::path::Path;

#[test]
fn b_v2_missing_pdf_png_first_host_io_status_failure_still_queues_all_duplicate_rest() -> TestResult
{
    for name in ["missing.pdf", "missing.PNG"] {
        with_fixture(|f| missing_first(f, name))?;
    }
    Ok(())
}

fn missing_first(f: &mut BFixture, name: &str) -> TestResult {
    let old = f.seed_active()?;
    let bad = f.path(name);
    let rest = f.path("rest.md");
    let add = f.c_add(
        "unknown",
        vec![bad.clone(), rest.clone(), rest.clone()],
        false,
    );
    stages::success(&add.save_before_open?);
    status::missing(&add.first.ok_or("first")?, &bad, false)?;
    assert_eq!(helpers::pending(f), vec![rest.clone(), rest.clone()]);
    assert_eq!(f.nav.active_path(), Some(old.as_path()));
    assert_eq!(f.nav.scroll_to_line(), Some(37));
    helpers::all(f, &[(old.clone(), false)], Some(0), &["x".into()])?;
    let poll = f.c_poll(true);
    assert!(poll.repaint_required);
    stages::success(&saved(poll.selection.ok_or("poll")?)?);
    helpers::all(
        f,
        &[(old.clone(), false), (rest.clone(), false)],
        Some(0),
        &expected::ancestors(&bad),
    )?;
    duplicate_poll(f, &rest)?;
    assert!(!bad.try_exists()?);
    assert!(!rest.try_exists()?);
    Ok(())
}

fn duplicate_poll(f: &mut BFixture, path: &Path) -> TestResult {
    let bytes = super::disk(f)?;
    let poll = f.c_poll(false);
    assert!(poll.repaint_required);
    assert_eq!(poll.popped.as_deref(), Some(path));
    let selected = poll.selection.ok_or("duplicate")?;
    assert!(matches!(
        selected.outcome,
        super::DocumentSelectionOutcome::BackgroundExisting
    ));
    assert!(selected.append_save.is_none());
    assert!(selected.unavailable.is_empty());
    assert_eq!(super::disk(f)?, bytes);
    assert!(helpers::pending(f).is_empty());
    Ok(())
}

#[test]
fn b_v2_missing_pdf_png_direct_restore_lazy_pin_applies_without_cannot_open_status() -> TestResult {
    for name in ["missing.pdf", "missing.PNG"] {
        for pin in [false, true] {
            with_fixture(|f| {
                let old = f.seed_active()?;
                let path = f.path(name);
                Records::push(&mut f.nav.registry, &path, !pin, Payload::Unloaded);
                Records::recent(&mut f.nav.registry, &path, pin);
                let report = f.c_restore(false).ok_or("restore")?;
                status::missing(&report.selection, &path, true)?;
                stages::success(&report.final_save?);
                let tabs = if pin {
                    vec![(path.clone(), true), (old, false)]
                } else {
                    vec![(old, false), (path.clone(), false)]
                };
                helpers::all(
                    f,
                    &tabs,
                    Some(if pin { 0 } else { 1 }),
                    &expected::ancestors(&path),
                )?;
                unloaded_active(f, &path)?;
                Ok(())
            })?;
        }
    }
    Ok(())
}

fn unloaded_active(f: &BFixture, path: &Path) -> TestResult {
    assert!(f.nav.active_host().is_none());
    assert_eq!(f.nav.active_path(), Some(path));
    assert!(!path.try_exists()?);
    Ok(())
}
