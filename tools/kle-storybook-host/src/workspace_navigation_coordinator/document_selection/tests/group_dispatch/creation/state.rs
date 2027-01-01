use super::{
    BFixture, TestResult, capture::Slots, helpers, initial_groups_plus, six, stages, undelivered,
    with_fixture,
};
use crate::text_document_registry::direct_selection::fixture::Records;

fn check_preserved_slots(f: &BFixture, before: &Slots) -> TestResult {
    before.check(
        f,
        &[0, 1, 2, 3, 4, 5],
        &[false, false, false, false, false, false],
        None,
    )?;
    before.recent_unchanged(f);
    Ok(())
}

#[test]
fn i5_all_current_payloads_both_rcs_dirty_readonly_recent_pin_and_active_preserved() -> TestResult {
    with_fixture(|f| {
        let six = six::seed(f, true)?;
        let before = Slots::new(f);
        let members = six.paths.clone();
        let report = f.i5_create("six", "raw", members.clone(), true);
        undelivered(&report);
        stages::success(&report.dispatch.save_before_open?);
        assert!(report.dispatch.to_open.is_empty());
        assert!(report.dispatch.first.is_none());
        assert!(report.dispatch.enqueued.is_empty());
        check_preserved_slots(f, &before)?;
        assert_eq!(Records::capture(&f.nav.registry).active, Some(4));
        assert_eq!(f.nav.scroll_to_line(), Some(37));
        assert!(f.nav.search_modal_open());
        let tabs = members
            .iter()
            .cloned()
            .map(|p| (p, false))
            .collect::<Vec<_>>();
        helpers::with_groups(
            f,
            &tabs,
            Some(4),
            initial_groups_plus(&report.group_id, "six", "raw", &members),
        )?;
        six.bytes()
    })
}

#[test]
fn i5_existing_slots_with_active_none_are_not_activated_or_materialized() -> TestResult {
    with_fixture(|f| {
        let six = six::seed(f, true)?;
        Records::active(&mut f.nav.registry, None);
        let before = Slots::new(f);
        let report = f.i5_create("none", "", six.paths.clone(), false);
        undelivered(&report);
        stages::success(&report.dispatch.save_before_open?);
        check_preserved_slots(f, &before)?;
        assert_eq!(Records::capture(&f.nav.registry).active, None);
        assert!(f.nav.active_host().is_none());
        let tabs = six
            .paths
            .iter()
            .cloned()
            .map(|p| (p, false))
            .collect::<Vec<_>>();
        helpers::with_groups(
            f,
            &tabs,
            None,
            initial_groups_plus(&report.group_id, "none", "", &six.paths),
        )?;
        six.bytes()
    })
}
