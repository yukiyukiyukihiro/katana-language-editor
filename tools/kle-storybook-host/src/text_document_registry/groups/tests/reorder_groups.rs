use super::cases::{ROWS, expected};
use super::{TestResult, TextReorderOutcome, TextTabGroups, disk, fixture, intent, value, with_fs};

fn initial() -> TextTabGroups {
    TextTabGroups::new(vec![
        value("g", &["A", "B", "B", "X"]),
        value("h", &["B", "C"]),
        value("demo", &["B"]),
    ])
}

#[test]
fn nested_option_literal_model_and_explicit_cleanup() -> TestResult {
    with_fs(|root| {
        for to in [1, 4] {
            for row in ROWS {
                let (mut registry, paths) = fixture(root)?;
                let mut groups = initial();
                let outcome = groups.reorder_document(&mut registry, 1, to, intent(row.input))?;
                assert_eq!(
                    outcome,
                    if to == 1 {
                        TextReorderOutcome::SamePositionProcessed
                    } else {
                        TextReorderOutcome::MoveProcessed
                    }
                );
                assert_eq!(groups.groups(), expected(row.model));
                groups.cleanup_empty_groups(&registry);
                assert_eq!(groups.groups(), expected(row.clean));
                disk(&paths)?;
            }
        }
        Ok(())
    })
}

#[test]
fn duplicate_id_first_name_demo_and_collapsed_are_not_rejected() -> TestResult {
    with_fs(|root| {
        let (mut registry, paths) = fixture(root)?;
        let mut first = value("g", &["B"]);
        first.name = "Demo".into();
        first.collapsed = true;
        let mut second = value("g", &["C"]);
        second.name = "second".into();
        let mut groups =
            TextTabGroups::new(vec![first.clone(), second.clone(), value("h", &["A", "B"])]);
        groups.reorder_document(&mut registry, 1, 1, intent(Some(Some("g"))))?;
        assert_eq!(
            groups.groups(),
            [first.clone(), second.clone(), value("h", &["A"])]
        );
        groups.cleanup_empty_groups(&registry);
        assert_eq!(groups.groups(), [first, second, value("h", &["A"])]);
        disk(&paths)
    })
}
