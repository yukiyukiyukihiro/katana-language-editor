use super::{
    BFixture, DocumentSelectionOutcome, TestResult, capture::Slots, expected, helpers, six, stages,
    with_fixture,
};
use std::fs;

#[test]
fn direct_restore_six_current_slots_both_saved_pins_success_and_retained_failure() -> TestResult {
    for saved_pin in [false, true] {
        for succeeds in [false, true] {
            with_fixture(|f| run(f, saved_pin, succeeds))?;
        }
    }
    Ok(())
}

fn run(f: &mut BFixture, saved_pin: bool, succeeds: bool) -> TestResult {
    let six = six::seed(f, saved_pin)?;
    if !succeeds {
        fs::write(&six.paths[5], [255])?;
    }
    let before = Slots::new(f);
    let queue = vec![f.path("pending.md"), six.paths[5].clone()];
    f.nav.pending_document_loads.extend(queue.clone());
    let report = f.c_restore(true).ok_or("restore")?;
    if !succeeds {
        super::status::markers(&report.selection, true);
    }
    assert_eq!(report.path.as_os_str(), six.paths[5].as_os_str());
    assert_eq!(report.saved_pin, saved_pin);
    assert!(report.selection.append_save.is_none());
    stages::success(&report.final_save?);
    selected(f, succeeds, report.selection.outcome)?;
    layout(f, &before, &six, saved_pin, succeeds)?;
    assert_eq!(helpers::pending(f), queue);
    restored_outer(f);
    assert!(!report.selection.unavailable.is_empty());
    six.recent(f);
    six.bytes()?;
    target_bytes(&six, succeeds)?;
    Ok(())
}

fn target_bytes(six: &six::Six, succeeds: bool) -> TestResult {
    let bytes = if succeeds {
        b"disk".to_vec()
    } else {
        vec![255]
    };
    assert_eq!(fs::read(&six.paths[5])?, bytes);
    Ok(())
}

fn restored_outer(f: &BFixture) {
    assert_eq!(f.nav.scroll_to_line(), None);
    assert!(f.nav.search_modal_open());
}

fn selected(f: &BFixture, succeeds: bool, outcome: DocumentSelectionOutcome) -> TestResult {
    match (succeeds, outcome) {
        (true, DocumentSelectionOutcome::ReusedText) => loaded(f),
        (false, DocumentSelectionOutcome::RetainedUnloaded(_error)) => {
            assert!(f.nav.active_host().is_none());
            Ok(())
        }
        (success, outcome) => Err(format!("restore {success}: {outcome:?}").into()),
    }
}

pub(super) fn layout(
    f: &BFixture,
    before: &Slots,
    six: &six::Six,
    pin: bool,
    loaded: bool,
) -> TestResult {
    let (order, pins, active) = if pin {
        (
            [0, 5, 1, 2, 3, 4],
            [true, true, false, false, false, false],
            1,
        )
    } else {
        (
            [0, 1, 2, 3, 4, 5],
            [true, false, false, false, false, false],
            5,
        )
    };
    before.check(f, &order, &pins, if loaded { Some(5) } else { None })?;
    let tabs = order
        .iter()
        .enumerate()
        .map(|(i, source)| (six.paths[*source].clone(), pins[i]))
        .collect::<Vec<_>>();
    helpers::all(f, &tabs, Some(active), &expected::ancestors(&six.paths[5]))?;
    assert_eq!(f.nav.active_path(), Some(six.paths[5].as_path()));
    Ok(())
}

fn loaded(f: &BFixture) -> TestResult {
    let host = f.nav.active_host().ok_or("loaded")?;
    let state = host.state();
    assert_eq!(state.text, "disk");
    assert!(state.read_only);
    assert!(!state.dirty);
    assert_eq!(state.undo_len, 0);
    assert_eq!(state.redo_len, 0);
    super::preservation::reject_readonly(host)
}
