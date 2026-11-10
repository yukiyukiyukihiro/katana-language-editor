use super::{SavedRegistry, initial, open_abc, value};
use crate::{TextTabGroups, text_document_registry::tests::TestResult};
use std::path::PathBuf;

#[test]
fn empty_create_prunes_old_empty_but_retains_new_empty_and_raw_id() -> TestResult {
    let mut registry = open_abc()?;
    let saved = SavedRegistry::capture(&registry)?;
    let mut groups = initial();
    let result = groups.prepare_create("g".into(), "".into(), "".into(), vec![], &mut registry);
    assert_eq!(result.group_id, "g");
    assert!(result.to_open.is_empty());
    assert_eq!(
        groups.groups(),
        &[
            value("g", "S1", "c1", true, &["A", "B", "A"]),
            value("g", "S2", "c2", false, &["A"]),
            value("demo", "D", "c3", true, &["A", "C"]),
            value("other", "O", "c5", true, &["C"]),
            value("g", "", "", false, &[]),
        ]
    );
    saved.assert_preserved(&registry, &[true, false, true])?;
    Ok(())
}

#[test]
fn empty_add_only_prunes_when_target_exists_and_is_not_demo() -> TestResult {
    for (id, prune) in [("g", true), ("unknown", false), ("demo", false)] {
        let mut registry = open_abc()?;
        let saved = SavedRegistry::capture(&registry)?;
        let mut groups = initial();
        assert!(groups.prepare_add(id, vec![], &mut registry).is_empty());
        let mut expected = vec![
            value("g", "S1", "c1", true, &["A", "B", "A"]),
            value("g", "S2", "c2", false, &["A"]),
            value("demo", "D", "c3", true, &["A", "C"]),
        ];
        if !prune {
            expected.push(value("empty", "E", "c4", false, &[]));
        }
        expected.push(value("other", "O", "c5", true, &["C"]));
        assert_eq!(groups.groups(), expected);
        saved.assert_preserved(&registry, &[true, false, true])?;
    }
    Ok(())
}

#[test]
fn duplicate_targets_first_empty_second_nonempty_or_both_empty() -> TestResult {
    for second in [vec!["B"], vec![]] {
        let mut registry = open_abc()?;
        let mut groups = TextTabGroups::new(vec![
            value("g", "Demo", "first", true, &[]),
            value("g", "second", "second", false, &second),
            value("else", "discard", "third", true, &[]),
        ]);
        assert!(
            groups
                .prepare_add("g", vec![PathBuf::from("A")], &mut registry)
                .is_empty()
        );
        assert_eq!(
            groups.groups(),
            &[
                value("g", "Demo", "first", true, &["A"]),
                value("g", "second", "second", false, &second),
            ]
        );
    }
    Ok(())
}

#[test]
fn demo_display_name_is_normal_target_but_demo_id_is_not() -> TestResult {
    let mut registry = open_abc()?;
    let mut groups = TextTabGroups::new(vec![
        value("demo", "Demo", "d", false, &["A"]),
        value("normal", "Demo", "n", true, &[]),
    ]);
    assert!(
        groups
            .prepare_add("normal", vec![PathBuf::from("A")], &mut registry)
            .is_empty()
    );
    assert_eq!(
        groups.groups(),
        &[value("normal", "Demo", "n", true, &["A"])]
    );
    Ok(())
}

#[test]
fn create_preserves_whitespace_id_name_and_color_without_sanitizing() -> TestResult {
    let mut registry = open_abc()?;
    let mut groups = TextTabGroups::new(vec![value("normal", "Demo", "n", true, &["A"])]);
    let result = groups.prepare_create(
        " demo ".into(),
        "Demo".into(),
        " arbitrary ".into(),
        vec![],
        &mut registry,
    );
    assert_eq!(result.group_id, " demo ");
    assert_eq!(
        groups.groups(),
        &[
            value("normal", "Demo", "n", true, &["A"]),
            value(" demo ", "Demo", " arbitrary ", false, &[]),
        ]
    );
    Ok(())
}

#[test]
fn empty_duplicate_targets_survive_empty_add_and_id_is_not_sanitized() -> TestResult {
    let mut registry = open_abc()?;
    let mut groups = TextTabGroups::new(vec![
        value("", "first", "c", true, &[]),
        value("", "second", "d", false, &[]),
        value("other", "third", "e", true, &[]),
    ]);
    assert!(groups.prepare_add("", vec![], &mut registry).is_empty());
    assert_eq!(
        groups.groups(),
        &[
            value("", "first", "c", true, &[]),
            value("", "second", "d", false, &[]),
        ]
    );
    Ok(())
}
