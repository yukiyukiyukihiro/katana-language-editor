use super::{BFixture, TestResult, capture::Slots, helpers, six, stages, with_fixture};
use crate::text_document_registry::direct_selection::fixture::Records;

#[test]
fn d01_d15_d16_prepare_and_existing_polls_preserve_all_six_current_payloads_and_rcs() -> TestResult
{
    with_fixture(|f| {
        let six = six::seed(f, false)?;
        let before = Slots::new(f);
        let missing_first = f.path("new-missing.md");
        let report = f.c_add(
            "unknown",
            vec![
                missing_first.clone(),
                six.paths[5].clone(),
                six.paths[4].clone(),
            ],
            true,
        );
        stages::success(&report.save_before_open?);
        assert!(report.first.ok_or("first")?.append_save.is_none());
        all_six(&before, f)?;
        assert_eq!(Records::capture(&f.nav.registry).recent.len(), 2);
        f.nav.pending_document_loads.extend(six.paths.clone());
        consume_six(f, &before)?;
        six_json(f, &six)?;
        assert_eq!(f.nav.scroll_to_line(), Some(37));
        assert!(f.workspace.expanded_directories.contains(f.root.as_path()));
        six.bytes()
    })
}

#[test]
fn d10_poll_existing_unloaded_and_loaded_deleted_readonly_are_noops_but_repaint() -> TestResult {
    with_fixture(|f| {
        let six = six::seed(f, true)?;
        std::fs::remove_file(&six.paths[3])?;
        stages::success(&f.c_add("unknown", vec![], false).save_before_open?);
        let before = Slots::new(f);
        f.nav
            .pending_document_loads
            .extend([six.paths[3].clone(), six.paths[5].clone()]);
        let bytes = super::disk(f)?;
        for path in [&six.paths[3], &six.paths[5]] {
            existing_tick(f, path, &before, &bytes)?;
        }
        assert_eq!(f.nav.active_path(), Some(six.paths[4].as_path()));
        assert!(!six.paths[3].try_exists()?);
        assert_eq!(f.workspace.expanded_directories, ["x".into()].into());
        Ok(())
    })
}

fn all_six(before: &Slots, f: &BFixture) -> TestResult {
    before.check(
        f,
        &[0, 1, 2, 3, 4, 5],
        &[true, false, false, false, false, false],
        None,
    )?;
    assert_eq!(Records::capture(&f.nav.registry).active, Some(4));
    before.recent_unchanged(f);
    Ok(())
}

fn consume_six(f: &mut BFixture, before: &Slots) -> TestResult {
    for remaining in (0..6).rev() {
        let bytes = super::disk(f)?;
        let poll = f.c_poll(false);
        assert!(poll.repaint_required);
        let selected = poll.selection.ok_or("poll")?;
        assert!(matches!(
            selected.outcome,
            super::DocumentSelectionOutcome::BackgroundExisting
        ));
        assert!(selected.append_save.is_none());
        assert_eq!(helpers::pending(f).len(), remaining);
        assert_eq!(super::disk(f)?, bytes);
        all_six(before, f)?;
    }
    Ok(())
}

fn existing_tick(
    f: &mut BFixture,
    path: &std::path::Path,
    before: &Slots,
    bytes: &[Vec<u8>],
) -> TestResult {
    let poll = f.c_poll(false);
    assert_eq!(poll.popped.as_deref(), Some(path));
    let selected = poll.selection.ok_or("poll")?;
    assert!(matches!(
        selected.outcome,
        super::DocumentSelectionOutcome::BackgroundExisting
    ));
    assert!(selected.append_save.is_none());
    assert!(poll.repaint_required);
    all_six(before, f)?;
    assert_eq!(super::disk(f)?, bytes);
    Ok(())
}

fn six_json(f: &BFixture, six: &six::Six) -> TestResult {
    let tabs = six
        .paths
        .iter()
        .enumerate()
        .map(|(i, p)| (p.clone(), i == 0))
        .collect::<Vec<_>>();
    helpers::all(f, &tabs, Some(4), &["x".into()])
}
