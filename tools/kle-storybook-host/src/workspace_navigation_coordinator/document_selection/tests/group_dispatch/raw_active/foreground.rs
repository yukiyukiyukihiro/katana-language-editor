use super::{
    Case, DocumentSelectionOutcome, Payload, Slots, TestResult, expected, json, stages,
    with_fixture,
};
use crate::text_document_registry::direct_selection::fixture::Records;

#[test]
fn raw91_existing_foreground_first_contrast_becomes_valid_first_after_pin_sort() -> TestResult {
    with_fixture(|f| {
        let case = Case::new(f)?;
        Records::push(
            &mut f.nav.registry,
            &case.six.paths[3],
            false,
            Payload::Unloaded,
        );
        let before = Slots::new(f);
        Records::recent(&mut f.nav.registry, &case.six.paths[3], false);
        let report = f.c_restore(false).ok_or("existing restore")?;
        assert!(matches!(
            report.selection.outcome,
            DocumentSelectionOutcome::ReusedText
        ));
        assert!(report.selection.append_save.is_none());
        stages::success(&report.final_save?);
        first_state(f, &case, &before)?;
        valid_json(f, &case)
    })
}

fn first_state(f: &super::BFixture, case: &Case, before: &Slots) -> TestResult {
    before.check(
        f,
        &[0, 5, 1, 2, 3, 4, 6],
        &[true, true, false, false, false, false, false],
        None,
    )?;
    before.recent_unchanged(f);
    assert_eq!(Records::capture(&f.nav.registry).active, Some(4));
    assert_eq!(f.nav.active_path(), Some(case.six.paths[3].as_path()));
    assert!(
        f.nav
            .active_host()
            .ok_or("FIRST readonly host")?
            .state()
            .read_only
    );
    assert_eq!(f.nav.scroll_to_line(), None);
    assert!(f.nav.search_modal_open());
    case.unchanged_queue(f);
    case.bytes()
}

fn valid_json(f: &super::BFixture, case: &Case) -> TestResult {
    let mut tabs = case.tabs(
        &[0, 5, 1, 2, 3, 4],
        &[true, true, false, false, false, false],
    );
    tabs.push((case.six.paths[3].clone(), false));
    json(
        f,
        &tabs,
        4,
        Some(&case.six.paths[3]),
        &expected::ancestors(&case.six.paths[3]),
    )
}
