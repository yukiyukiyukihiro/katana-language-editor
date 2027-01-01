use super::super::support::{assert_queue, capture, readonly};
use super::state::{roundtrip, seed};
use super::{
    TestResult, TextReorderError, TextReorderOutcome, TextTabGroups, disk, fixture, intent, layout,
    with_fs,
};
use crate::text_document_registry::tests::explicit_text;
use std::path::Path;

struct Case {
    from: usize,
    to: usize,
    demo: bool,
    slots: [usize; 4],
    active: Option<usize>,
    outcome: Result<TextReorderOutcome, TextReorderError>,
}

const CASES: &[Case] = &[
    Case {
        from: 0,
        to: 4,
        demo: false,
        slots: [1, 3, 2, 0],
        active: Some(3),
        outcome: Ok(TextReorderOutcome::MoveProcessed),
    },
    Case {
        from: 1,
        to: 1,
        demo: false,
        slots: [1, 3, 0, 2],
        active: Some(2),
        outcome: Ok(TextReorderOutcome::SamePositionProcessed),
    },
    Case {
        from: 0,
        to: 4,
        demo: true,
        slots: [0, 1, 2, 3],
        active: Some(0),
        outcome: Ok(TextReorderOutcome::DemoMoveSkipped),
    },
    Case {
        from: 4,
        to: 0,
        demo: false,
        slots: [0, 1, 2, 3],
        active: Some(0),
        outcome: Ok(TextReorderOutcome::InvalidDifferentPositionSkipped),
    },
    Case {
        from: 4,
        to: 4,
        demo: false,
        slots: [0, 1, 2, 3],
        active: Some(0),
        outcome: Err(TextReorderError::InvalidSamePosition {
            from: 4,
            to: 4,
            len: 4,
        }),
    },
];

#[test]
fn all_outcomes_and_intents_preserve_nonempty_history_effects_and_raw_queue() -> TestResult {
    with_fs(|root| {
        for case in CASES {
            for input in [
                None,
                Some(None),
                Some(Some("g")),
                Some(Some("missing")),
                Some(Some("demo")),
            ] {
                check_case(root, case, input)?;
            }
        }
        Ok(())
    })
}

fn check_case(root: &Path, case: &Case, input: Option<Option<&str>>) -> TestResult {
    let (mut registry, paths) = fixture(root)?;
    seed(&mut registry, &paths)?;
    if case.demo {
        registry.records[0].raw_path = "Katana://Demo/a.md".into();
    }
    let hosts = registry
        .records
        .iter()
        .map(|record| Ok(explicit_text(record)?.clone()))
        .collect::<TestResult<Vec<_>>>()?;
    let saved = capture(&registry)?;
    let queue = registry
        .recently_closed
        .clone()
        .into_iter()
        .collect::<Vec<_>>();
    let mut groups = TextTabGroups::new(vec![]);
    let result = groups.reorder_document(&mut registry, case.from, case.to, intent(input));
    assert_eq!(result, case.outcome);
    layout(&registry, &saved, &case.slots, case.active)?;
    assert_queue(&registry, &queue);
    roundtrip(&hosts[0])?;
    roundtrip(&hosts[1])?;
    readonly(&hosts[2])?;
    disk(&paths)
}
