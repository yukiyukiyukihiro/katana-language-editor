use super::super::super::BFixture;
use super::{Records, TestResult, expected, helpers, saved, stages, with_fixture};
use crate::{DocumentSelectionOutcome, SelectionIntent};

mod support;

#[test]
fn d08_macos_eilseq_raw_registry_and_background_remain_distinct_unloaded() -> TestResult {
    with_fixture(|f| {
        let [one, two] = support::rejected_paths(f)?;
        assert_eq!(f.nav.registry.append_unloaded(&one), 0);
        assert_eq!(f.nav.registry.append_unloaded(&one), 0);
        support::raw_unloaded(f, std::slice::from_ref(&one));
        let report = f.select(&two, SelectionIntent::Background, false);
        assert!(matches!(
            report.outcome,
            DocumentSelectionOutcome::AppendedUnloaded
        ));
        stages::success(&saved(report)?);
        assert_eq!(f.nav.registry.append_unloaded(&two), 1);
        support::raw_unloaded(f, &[one.clone(), two.clone()]);
        helpers::all(
            f,
            &[(one.clone(), false), (two.clone(), false)],
            None,
            &["x".into()],
        )?;
        existing_background(f, &one)?;
        existing_background(f, &two)?;
        support::raw_unloaded(f, &[one, two]);
        assert!(helpers::pending(f).is_empty());
        Ok(())
    })
}

fn existing_background(f: &mut BFixture, path: &std::path::Path) -> TestResult {
    let disk = helpers::disk(f)?;
    let documents = f.documents.clone();
    let report = f.select(path, SelectionIntent::Background, false);
    assert!(matches!(
        report.outcome,
        DocumentSelectionOutcome::BackgroundExisting
    ));
    assert!(report.append_save.is_none());
    assert!(report.unavailable.is_empty());
    assert_eq!(helpers::disk(f)?, disk);
    assert_eq!(f.documents, documents);
    Ok(())
}

#[test]
fn d08_macos_eilseq_lossy_group_removal_raw_unpin_failed_open_then_background() -> TestResult {
    with_fixture(|f| {
        let [one, two] = support::rejected_paths(f)?;
        let io = match std::fs::canonicalize(&two) {
            Err(error) => error,
            Ok(_) => return Err("raw path unexpectedly resolved".into()),
        };
        super::seed_lossy(f, &one, &two);
        let add = f.c_add("unknown", vec![one.clone(), two.clone()], false);
        stages::success(&add.save_before_open?);
        assert_eq!(add.to_open, vec![two.clone()]);
        assert!(add.enqueued.is_empty());
        support::failed_open(&add.first.ok_or("foreground report")?, &two, &io)?;
        support::raw_unloaded(f, std::slice::from_ref(&one));
        support::group_json(f, &[(one.clone(), false)], &["x".into()])?;
        f.nav.pending_document_loads.push_back(two.clone());
        append_queued(f, &two)?;
        support::raw_unloaded(f, &[one.clone(), two.clone()]);
        support::group_json(
            f,
            &[(one, false), (two.clone(), false)],
            &expected::ancestors(&two),
        )?;
        assert!(helpers::pending(f).is_empty());
        Ok(())
    })
}

fn append_queued(f: &mut BFixture, path: &std::path::Path) -> TestResult {
    let poll = f.c_poll(false);
    assert!(poll.repaint_required);
    assert_eq!(poll.popped.ok_or("popped")?.as_os_str(), path.as_os_str());
    let report = poll.selection.ok_or("selection")?;
    assert!(matches!(
        report.outcome,
        DocumentSelectionOutcome::AppendedUnloaded
    ));
    stages::success(&saved(report)?);
    Ok(())
}
