use super::{Case, TestResult, expected, json, raw, stages, status, with_fixture};
use crate::text_document_registry::direct_selection::fixture::Records;

#[test]
fn raw91_empty_recent_restore_is_noop_without_save_or_normalization() -> TestResult {
    with_fixture(|f| {
        let case = Case::new(f)?;
        f.nav.registry.clear_recently_closed();
        stages::success(&f.c_add("unknown", vec![], false).save_before_open?);
        let before = super::Slots::new(f);
        let bytes = super::super::helpers::disk(f)?;
        assert!(f.c_restore(true).is_none());
        raw(f);
        before.check(
            f,
            &[0, 1, 2, 3, 4, 5],
            &[true, false, false, false, false, true],
            None,
        )?;
        before.recent_unchanged(f);
        assert!(Records::capture(&f.nav.registry).recent.is_empty());
        case.unchanged_queue(f);
        assert_eq!(super::super::helpers::disk(f)?, bytes);
        case.bytes()?;
        let tabs = case.tabs(
            &[0, 1, 2, 3, 4, 5],
            &[true, false, false, false, false, true],
        );
        json(f, &tabs, 91, None, &["x".into()])
    })
}

#[test]
fn raw91_new_failure_restore_still_sorts_pins_and_final_saves_raw91_null_path() -> TestResult {
    for pin in [false, true] {
        with_fixture(|f| {
            let case = Case::new(f)?;
            let bad = f.path("restore/missing.md");
            Records::recent(&mut f.nav.registry, &bad, pin);
            let report = f.c_restore(false).ok_or("restore failure")?;
            assert_eq!(report.saved_pin, pin);
            assert_eq!(report.path.as_os_str(), bad.as_os_str());
            status::missing(&report.selection, &bad, false)?;
            stages::success(&report.final_save?);
            raw(f);
            case.preserved(
                f,
                &[0, 5, 1, 2, 3, 4],
                &[true, true, false, false, false, false],
            )?;
            case.unchanged_queue(f);
            let tabs = case.tabs(
                &[0, 5, 1, 2, 3, 4],
                &[true, true, false, false, false, false],
            );
            json(f, &tabs, 91, None, &expected::ancestors(&bad))?;
            assert!(!bad.try_exists()?);
            Ok(())
        })?;
    }
    Ok(())
}
