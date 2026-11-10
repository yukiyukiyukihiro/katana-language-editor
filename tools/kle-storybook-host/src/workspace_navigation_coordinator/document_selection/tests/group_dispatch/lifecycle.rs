use super::{TestResult, capture::Slots, helpers, six, stages, with_fixture};
use crate::{TextReorderOutcome, text_document_registry::direct_selection::fixture::Records};

#[test]
fn d24_existing_reorder_snapshot_close_keep_unloaded_payloads_and_pending_queue() -> TestResult {
    with_fixture(|f| {
        let six = six::seed(f, false)?;
        let before = Slots::new(f);
        f.nav
            .pending_document_loads
            .extend([six.paths[1].clone(), six.paths[5].clone()]);
        let queue = helpers::pending(f);
        assert_eq!(
            f.groups.reorder_document(&mut f.nav.registry, 5, 1, None)?,
            TextReorderOutcome::MoveProcessed
        );
        before.check(
            f,
            &[0, 5, 1, 2, 3, 4],
            &[true, true, false, false, false, false],
            None,
        )?;
        assert_eq!(Records::capture(&f.nav.registry).active, Some(5));
        stages::success(&f.c_add("unknown", vec![], false).save_before_open?);
        reorder_json(f, &six)?;
        close_missing(f, &six, &before)?;
        assert_eq!(helpers::pending(f), queue);
        let recent = Records::capture(&f.nav.registry).recent;
        assert_eq!(recent.len(), 3);
        assert_eq!(recent[2], (six.paths[1].clone(), false));
        assert_eq!(Records::capture(&f.nav.registry).active, Some(4));
        six.bytes()
    })
}

fn reorder_json(f: &super::BFixture, six: &six::Six) -> TestResult {
    let tabs = [0, 5, 1, 2, 3, 4]
        .iter()
        .enumerate()
        .map(|(i, s)| (six.paths[*s].clone(), i < 2))
        .collect::<Vec<_>>();
    helpers::all(f, &tabs, Some(5), &["x".into()])
}

fn close_missing(f: &mut super::BFixture, six: &six::Six, before: &Slots) -> TestResult {
    assert_eq!(f.nav.registry.force_close(2), Some(six.paths[1].clone()));
    before.check(
        f,
        &[0, 5, 2, 3, 4],
        &[true, true, false, false, false],
        None,
    )
}

#[test]
fn d24_existing_pin_sort_has_no_load_and_retains_all_current_six_payloads() -> TestResult {
    with_fixture(|f| {
        let six = six::seed(f, false)?;
        let before = Slots::new(f);
        f.nav.pending_document_loads.push_back(six.paths[1].clone());
        assert_eq!(f.nav.registry.toggle_pin(1), Some(true));
        before.check(
            f,
            &[0, 1, 5, 2, 3, 4],
            &[true, true, true, false, false, false],
            None,
        )?;
        before.recent_unchanged(f);
        assert_eq!(Records::capture(&f.nav.registry).active, Some(5));
        assert_eq!(helpers::pending(f), vec![six.paths[1].clone()]);
        six.bytes()
    })
}

#[test]
fn d24_existing_group_collapse_close_never_materialize_or_drop_pending() -> TestResult {
    with_fixture(|f| {
        let six = six::seed(f, false)?;
        let before = Slots::new(f);
        f.groups = crate::TextTabGroups::new(vec![crate::TextTabGroup {
            id: "z".into(),
            name: "z".into(),
            color_hex: "#123456".into(),
            collapsed: false,
            members: vec![
                six.paths[1].to_string_lossy().into_owned(),
                six.paths[5].to_string_lossy().into_owned(),
            ],
        }]);
        Records::active(&mut f.nav.registry, Some(5));
        f.nav.pending_document_loads.push_back(six.paths[5].clone());
        f.groups.toggle_collapse("z", &mut f.nav.registry);
        before.check(
            f,
            &[0, 1, 2, 3, 4, 5],
            &[true, false, false, false, false, true],
            None,
        )?;
        assert_eq!(Records::capture(&f.nav.registry).active, Some(0));
        f.groups.close_group("z", &mut f.nav.registry);
        closed_group(f, &six, &before)?;
        six.bytes()
    })
}

fn closed_group(f: &mut super::BFixture, six: &six::Six, before: &Slots) -> TestResult {
    before.check(f, &[0, 2, 3, 4], &[true, false, false, false], None)?;
    assert_eq!(Records::capture(&f.nav.registry).active, Some(0));
    assert_eq!(helpers::pending(f), vec![six.paths[5].clone()]);
    let recent = Records::capture(&f.nav.registry).recent;
    assert_eq!(recent.len(), 4);
    assert_eq!(recent[2], (six.paths[1].clone(), false));
    assert_eq!(recent[3], (six.paths[5].clone(), true));
    stages::success(&f.c_add("unknown", vec![], false).save_before_open?);
    let tabs = [0, 2, 3, 4]
        .iter()
        .map(|i| (six.paths[*i].clone(), *i == 0))
        .collect::<Vec<_>>();
    helpers::with_groups(f, &tabs, Some(0), serde_json::json!([]))
}
