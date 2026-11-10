use super::{TestResult, expected::Expected, fixture::with_fixture, model, runner, stages};
use crate::{TextReorderOutcome as Outcome, TextTabGroups};

#[test]
fn j1_move_saves_complete_new_documents() -> TestResult {
    with_fixture(|f| {
        f.b0()?;
        let expected = model::moved(f);
        let before = super::filesystem::observe(&f.destinations())?;
        let report = runner::run(f, 1, 3, None, Outcome::MoveProcessed)?;
        stages::success(&report.persistence?);
        expected.assert_saved(f)?;
        let after = super::filesystem::observe(&f.destinations())?;
        for (old, new) in before.iter().zip(&after) {
            assert_ne!(old, new);
        }
        Ok(())
    })
}

#[test]
fn j2_same_position_three_membership_cases() -> TestResult {
    for (grouped, ghost_only) in [(false, false), (true, false), (true, true)] {
        with_fixture(|f| {
            f.b0()?;
            if ghost_only {
                f.groups = TextTabGroups::new(vec![
                    model::group(f, "g", &["X"]),
                    model::group(f, "h", &["B", "C"]),
                    model::group(f, "e", &[]),
                ]);
            }
            let expected = model::same(f, grouped, ghost_only);
            let target = if grouped { Some("g".to_owned()) } else { None };
            let old = super::filesystem::observe(&f.destinations())?;
            let report = runner::run(f, 1, 1, Some(target), Outcome::SamePositionProcessed)?;
            stages::success(&report.persistence?);
            expected.assert_saved(f)?;
            let new = super::filesystem::observe(&f.destinations())?;
            for (old, new) in old.iter().zip(&new) {
                assert_ne!(old, new);
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn j3_invalid_different_positions_still_cleanup_and_save() -> TestResult {
    for (from, to) in [(3, 0), (0, 4), (usize::MAX, 0)] {
        with_fixture(|f| {
            f.b0()?;
            let expected = model::skipped(f);
            let report = runner::run(f, from, to, None, Outcome::InvalidDifferentPositionSkipped)?;
            stages::success(&report.persistence?);
            expected.assert_saved(f)
        })?;
    }
    Ok(())
}

#[test]
fn j4_empty_invalid_different_still_emits_and_saves() -> TestResult {
    with_fixture(|f| {
        f.groups = TextTabGroups::new(vec![
            model::group(f, "g", &["X"]),
            model::group(f, "e", &[]),
        ]);
        let expected = Expected::new(f, &[], None, None, vec![]);
        let report = runner::run(f, 0, 1, None, Outcome::InvalidDifferentPositionSkipped)?;
        stages::success(&report.persistence?);
        expected.assert_saved(f)
    })
}

#[test]
fn adjacent_move_keeps_order_but_has_full_tail() -> TestResult {
    with_fixture(|f| {
        f.b0()?;
        let expected = model::skipped(f);
        let report = runner::run(f, 0, 1, None, Outcome::MoveProcessed)?;
        stages::success(&report.persistence?);
        expected.assert_saved(f)
    })
}
