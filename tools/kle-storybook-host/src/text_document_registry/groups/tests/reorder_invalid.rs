use super::{
    TestResult, TextReorderError, TextReorderOutcome, TextTabGroups, disk, fixture, intent, layout,
    value, with_fs,
};
use std::path::Path;

#[test]
fn invalid_same_typed_error_and_different_ok_leave_model_unchanged() -> TestResult {
    with_fs(|root| {
        for (len, slots) in [(0, &[][..]), (1, &[0][..]), (4, &[0, 1, 2, 3][..])] {
            for (from, to) in [
                (len, 0),
                (0, len + 1),
                (usize::MAX, 0),
                (0, usize::MAX),
                (len, len),
                (len + 1, len + 1),
                (usize::MAX, usize::MAX),
            ] {
                check_invalid(root, len, slots, from, to)?;
            }
        }
        Ok(())
    })
}

fn check_invalid(root: &Path, len: usize, slots: &[usize], from: usize, to: usize) -> TestResult {
    let (mut registry, paths) = fixture(root)?;
    registry.records.truncate(len);
    let saved = super::super::support::capture(&registry)?;
    let mut groups = TextTabGroups::new(vec![value("g", &["A", "A", "X"]), value("e", &[])]);
    let before = groups.clone();
    let active = registry.active;
    let queue = registry.recently_closed.clone();
    let result = groups.reorder_document(&mut registry, from, to, intent(Some(Some("g"))));
    assert_invalid_result(result, from, to, len);
    layout(&registry, &saved, slots, active)?;
    assert_eq!(groups, before);
    assert_eq!(registry.recently_closed, queue);
    disk(&paths)
}

fn assert_invalid_result(
    result: Result<TextReorderOutcome, TextReorderError>,
    from: usize,
    to: usize,
    len: usize,
) {
    if from == to {
        assert_eq!(
            result,
            Err(TextReorderError::InvalidSamePosition { from, to, len })
        );
    } else {
        assert_eq!(
            result,
            Ok(TextReorderOutcome::InvalidDifferentPositionSkipped)
        );
    }
}

#[test]
fn invalid_and_demo_different_skips_leave_cleanup_to_caller() -> TestResult {
    with_fs(|root| {
        check_skip_cleanup(root, false)?;
        check_skip_cleanup(root, true)
    })
}

fn check_skip_cleanup(root: &Path, demo: bool) -> TestResult {
    let (mut registry, paths) = fixture(root)?;
    if demo {
        registry.records[0].raw_path = "Katana://Demo/a.md".into();
    }
    let mut groups = TextTabGroups::new(vec![value("g", &["C", "C", "X"]), value("e", &[])]);
    let saved = super::super::support::capture(&registry)?;
    let (from, to, expected) = if demo {
        (0, 4, TextReorderOutcome::DemoMoveSkipped)
    } else {
        (4, 0, TextReorderOutcome::InvalidDifferentPositionSkipped)
    };
    assert_eq!(
        groups.reorder_document(&mut registry, from, to, None)?,
        expected
    );
    layout(&registry, &saved, &[0, 1, 2, 3], Some(1))?;
    assert_eq!(
        groups.groups(),
        [value("g", &["C", "C", "X"]), value("e", &[])]
    );
    groups.cleanup_empty_groups(&registry);
    assert_eq!(groups.groups(), [value("g", &["C", "C"])]);
    disk(&paths)
}

#[test]
fn singleton_same_and_adjacent_move_are_processed() -> TestResult {
    with_fs(|root| {
        for (to, expected) in [
            (0, TextReorderOutcome::SamePositionProcessed),
            (1, TextReorderOutcome::MoveProcessed),
        ] {
            let (mut registry, paths) = fixture(root)?;
            registry.records.truncate(1);
            registry.active = Some(0);
            let saved = super::super::support::capture(&registry)?;
            let mut groups = TextTabGroups::new(vec![value("g", &["A"])]);
            assert_eq!(
                groups.reorder_document(&mut registry, 0, to, None)?,
                expected
            );
            assert_eq!(groups.groups(), [value("g", &["A"])]);
            layout(&registry, &saved, &[0], Some(0))?;
            disk(&paths)?;
        }
        Ok(())
    })
}
