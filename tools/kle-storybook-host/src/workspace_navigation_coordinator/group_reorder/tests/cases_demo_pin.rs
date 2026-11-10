use super::{TestResult, expected::Expected, fixture::with_fixture, model, runner, stages};
use crate::text_document_registry::reorder_glue_fixture::ReorderFixture;
use crate::{TextReorderOutcome as Outcome, TextTabGroups};
use std::fs;

#[test]
fn j6_j7_demo_metadata_different_and_same_have_distinct_full_saves() -> TestResult {
    for same in [false, true] {
        run_demo_metadata_case(same)?;
    }
    Ok(())
}

fn run_demo_metadata_case(same: bool) -> TestResult {
    with_fixture(|f| {
        prepare_demo_metadata_case(f)?;
        let expected = demo_metadata_expected(f, same);
        let original = fs::read(f.path("A"))?;
        let report = runner::run(
            f,
            0,
            if same { 0 } else { 3 },
            Some(Some("h".into())),
            demo_outcome(same),
        )?;
        stages::success(&report.persistence?);
        expected.assert_saved(f)?;
        assert_eq!(fs::read(f.path("A"))?, original);
        Ok(())
    })
}

fn prepare_demo_metadata_case(f: &mut super::fixture::Fixture) -> TestResult {
    f.b0()?;
    ReorderFixture::seed_first_demo_raw_path(&mut f.nav.registry)?;
    f.groups = TextTabGroups::new(vec![
        model::group(f, "g", &["Demo", "X"]),
        model::group(f, "h", &["C"]),
        model::group(f, "e", &[]),
    ]);
    Ok(())
}

fn demo_metadata_expected(f: &super::fixture::Fixture, same: bool) -> Expected {
    let groups = if same {
        vec![model::group(f, "h", &["C"])]
    } else {
        vec![
            model::group(f, "g", &["Demo"]),
            model::group(f, "h", &["C"]),
        ]
    };
    Expected::new(
        f,
        &[("Demo", false), ("B", false), ("C", false)],
        Some(1),
        Some("B"),
        groups,
    )
}

fn demo_outcome(same: bool) -> Outcome {
    if same {
        Outcome::SamePositionProcessed
    } else {
        Outcome::DemoMoveSkipped
    }
}

#[test]
fn j8_noncontiguous_pins_sort_stably_after_move() -> TestResult {
    with_fixture(|f| {
        prepare_noncontiguous_pins(f)?;
        f.groups = TextTabGroups::new(vec![
            model::group(f, "g", &["A", "X"]),
            model::group(f, "e", &[]),
        ]);
        let expected = Expected::new(
            f,
            &[("B", true), ("D", true), ("C", false), ("A", false)],
            Some(3),
            Some("A"),
            vec![model::group(f, "g", &["A"])],
        );
        let report = runner::run(f, 0, 4, None, Outcome::MoveProcessed)?;
        stages::success(&report.persistence?);
        expected.assert_saved(f)
    })
}

fn prepare_noncontiguous_pins(f: &mut super::fixture::Fixture) -> TestResult {
    f.open(&["A", "B", "C", "D"])?;
    for index in 0..4 {
        assert_eq!(f.nav.registry.toggle_pin(index), Some(true));
    }
    let mut setup = TextTabGroups::new(vec![]);
    assert!(
        setup
            .prepare_add(
                "missing",
                vec![f.path("A"), f.path("C")],
                &mut f.nav.registry
            )
            .is_empty()
    );
    f.nav.registry.activate_text(&f.path("A"), false)?;
    assert_eq!(
        (0..4)
            .map(|i| f.nav.registry.is_pinned(i))
            .collect::<Vec<_>>(),
        vec![Some(false), Some(true), Some(false), Some(true)]
    );
    Ok(())
}
