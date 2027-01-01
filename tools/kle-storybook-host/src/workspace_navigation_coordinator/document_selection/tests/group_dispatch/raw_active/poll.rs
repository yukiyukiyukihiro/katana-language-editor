use super::{
    BFixture, Case, DocumentSelectionOutcome, TestResult, expected, helpers, json, raw, saved,
    stages, status, with_fixture,
};
use std::path::Path;

#[test]
fn raw91_first_new_failure_then_background_new_existing_keep_raw_index_and_null_path() -> TestResult
{
    with_fixture(|f| {
        let case = Case::new(f)?;
        let bad = f.path("failed/missing.md");
        let report = f.c_add("unknown", vec![bad.clone()], false);
        stages::success(&report.save_before_open?);
        status::missing(&report.first.ok_or("first failure")?, &bad, false)?;
        assert!(report.enqueued.is_empty());
        case.preserved(
            f,
            &[0, 1, 2, 3, 4, 5],
            &[true, false, false, false, false, true],
        )?;
        raw(f);
        case.unchanged_queue(f);
        let tabs = case.tabs(
            &[0, 1, 2, 3, 4, 5],
            &[true, false, false, false, false, true],
        );
        json(f, &tabs, 91, None, &["x".into()])?;
        new_poll(f, &case, &bad)?;
        existing_poll(f, &case, &bad)?;
        assert!(!bad.try_exists()?);
        Ok(())
    })
}

fn new_poll(f: &mut BFixture, case: &Case, bad: &Path) -> TestResult {
    let report = f.c_poll(true);
    assert_eq!(report.popped.as_ref(), Some(&case.queue[0]));
    assert!(report.repaint_required);
    let selected = report.selection.ok_or("new background")?;
    assert!(matches!(
        selected.outcome,
        DocumentSelectionOutcome::AppendedUnloaded
    ));
    stages::success(&saved(selected)?);
    assert_eq!(helpers::pending(f), vec![case.queue[1].clone()]);
    current(f, case, bad)
}

fn existing_poll(f: &mut BFixture, case: &Case, bad: &Path) -> TestResult {
    let before = super::super::helpers::disk(f)?;
    let report = f.c_poll(false);
    assert_eq!(report.popped.as_ref(), Some(&case.queue[1]));
    assert!(report.repaint_required);
    let selected = report.selection.ok_or("existing background")?;
    assert!(matches!(
        selected.outcome,
        DocumentSelectionOutcome::BackgroundExisting
    ));
    assert!(selected.append_save.is_none());
    assert!(selected.unavailable.is_empty());
    assert!(helpers::pending(f).is_empty());
    assert_eq!(super::super::helpers::disk(f)?, before);
    current(f, case, bad)
}

fn current(f: &BFixture, case: &Case, bad: &Path) -> TestResult {
    raw(f);
    case.slots.check_appended(
        f,
        &[0, 1, 2, 3, 4, 5],
        &[true, false, false, false, false, true],
        &case.queue[0],
    )?;
    case.slots.recent_unchanged(f);
    case.bytes()?;
    assert!(!case.queue[0].try_exists()?);
    let mut tabs = case.tabs(
        &[0, 1, 2, 3, 4, 5],
        &[true, false, false, false, false, true],
    );
    tabs.push((case.queue[0].clone(), false));
    let expanded = expected::ancestors(bad);
    assert_eq!(
        f.workspace.expanded_directories,
        expanded.iter().cloned().collect()
    );
    json(f, &tabs, 91, None, &expanded)
}
