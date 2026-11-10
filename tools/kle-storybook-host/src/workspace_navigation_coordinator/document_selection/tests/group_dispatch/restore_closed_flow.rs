use super::{
    BFixture, HostCapture, SelectionIntent, TestResult, capture::Slots, helpers, preservation,
    restore, saved, six, stages, with_fixture,
};
use crate::text_document_registry::direct_selection::fixture::Records;
use crate::{DocumentSelectionOutcome, FunctionalEditorHost};
use std::{fs, rc::Rc};

#[test]
fn t4_real_close_then_pending_placeholder_then_direct_restore_both_pins_and_failures() -> TestResult
{
    for pin in [false, true] {
        for succeeds in [false, true] {
            with_fixture(|f| run(f, pin, succeeds))?;
        }
    }
    Ok(())
}

fn run(f: &mut BFixture, pin: bool, succeeds: bool) -> TestResult {
    let (six, external) = close_to_placeholder(f, pin)?;
    if !succeeds {
        fs::write(&six.paths[5], [255])?;
    }
    let before = Slots::new(f);
    let old = HostCapture::new(&external);
    let queue = helpers::pending(f);
    let report = f.c_restore(true).ok_or("restore")?;
    assert!(report.selection.append_save.is_none());
    stages::success(&report.final_save?);
    outcome(f, report.selection, &external, succeeds)?;
    restore::layout(f, &before, &six, pin, succeeds)?;
    old.unchanged(&external)?;
    assert_eq!(helpers::pending(f), queue);
    six.recent(f);
    six.bytes()?;
    preservation::roundtrip(&external)?;
    assert_eq!(
        fs::read(&six.paths[5])?,
        if succeeds {
            b"disk".to_vec()
        } else {
            vec![255]
        }
    );
    Ok(())
}

fn close_to_placeholder(
    f: &mut BFixture,
    pin: bool,
) -> TestResult<(six::Six, FunctionalEditorHost)> {
    let six = six::seed(f, !pin)?;
    f.nav.registry.clear_recently_closed();
    Records::recent(&mut f.nav.registry, &six.old_recent, true);
    let selected = f.select(&six.paths[5], SelectionIntent::Foreground, false);
    assert!(matches!(
        selected.outcome,
        DocumentSelectionOutcome::ReusedText
    ));
    let external = f.nav.active_host().ok_or("target host")?.clone();
    preservation::prepare(&external)?;
    assert_eq!(f.nav.registry.force_close(5), Some(six.paths[5].clone()));
    f.nav
        .pending_document_loads
        .extend([six.paths[5].clone(), f.path("later.md")]);
    let poll = f.c_poll(false);
    assert!(poll.repaint_required);
    assert_eq!(poll.popped, Some(six.paths[5].clone()));
    stages::success(&saved(poll.selection.ok_or("placeholder poll")?)?);
    assert_eq!(f.nav.registry.is_pinned(5), Some(false));
    assert_eq!(Records::capture(&f.nav.registry).recent.len(), 2);
    Ok((six, external))
}

fn outcome(
    f: &BFixture,
    report: crate::DocumentSelectionReport,
    closed: &FunctionalEditorHost,
    succeeds: bool,
) -> TestResult {
    if succeeds {
        assert!(matches!(
            report.outcome,
            DocumentSelectionOutcome::ReusedText
        ));
        let current = f.nav.active_host().ok_or("fresh host")?;
        assert_eq!(current.state().text, "disk");
        assert!(current.state().read_only);
        assert!(!Rc::ptr_eq(&current.shared(), &closed.shared()));
        assert!(!Rc::ptr_eq(
            &current.effect_error_slot(),
            &closed.effect_error_slot()
        ));
        super::materialized::active(f, Some(closed))?;
    } else {
        retained(f, report)?;
    }
    Ok(())
}

fn retained(f: &BFixture, report: crate::DocumentSelectionReport) -> TestResult {
    super::status::markers(&report, true);
    assert!(matches!(
        report.outcome,
        DocumentSelectionOutcome::RetainedUnloaded(_error)
    ));
    assert!(f.nav.active_host().is_none());
    Ok(())
}
