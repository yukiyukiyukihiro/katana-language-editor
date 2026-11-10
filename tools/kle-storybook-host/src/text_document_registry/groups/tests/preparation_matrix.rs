use super::{SavedRegistry, assert_raw_paths, initial, input, open_abc, value};
use crate::text_document_registry::tests::TestResult;
use std::path::PathBuf;

#[test]
fn create_removes_all_old_matches_prunes_before_append_and_preserves_fields() -> TestResult {
    let mut registry = open_abc()?;
    let saved = SavedRegistry::capture(&registry)?;
    let mut groups = initial();
    let result = groups.prepare_create(
        "g".into(),
        "".into(),
        "not-a-color".into(),
        input(),
        &mut registry,
    );
    assert_eq!(result.group_id, "g");
    assert_raw_paths(&result.to_open, &[PathBuf::from("X"), PathBuf::from("X")]);
    assert_eq!(
        groups.groups(),
        &[
            value("g", "S1", "c1", true, &["B"]),
            value("demo", "D", "c3", true, &["C"]),
            value("other", "O", "c5", true, &["C"]),
            value("g", "", "not-a-color", false, &["A", "A", "X", "X"]),
        ]
    );
    saved.assert_preserved(&registry, &[false, false, true])?;
    Ok(())
}

#[test]
fn add_extends_only_first_target_and_keeps_empty_same_id_second() -> TestResult {
    let mut registry = open_abc()?;
    let saved = SavedRegistry::capture(&registry)?;
    let mut groups = initial();
    let to_open = groups.prepare_add("g", input(), &mut registry);
    assert_raw_paths(&to_open, &[PathBuf::from("X"), PathBuf::from("X")]);
    assert_eq!(
        groups.groups(),
        &[
            value("g", "S1", "c1", true, &["B", "A", "A", "X", "X"]),
            value("g", "S2", "c2", false, &[]),
            value("demo", "D", "c3", true, &["C"]),
            value("other", "O", "c5", true, &["C"]),
        ]
    );
    saved.assert_preserved(&registry, &[false, false, true])?;
    Ok(())
}

#[test]
fn unknown_and_demo_still_remove_and_unpin_without_pruning() -> TestResult {
    for id in ["unknown", "demo"] {
        let mut registry = open_abc()?;
        let saved = SavedRegistry::capture(&registry)?;
        let mut groups = initial();
        let to_open = groups.prepare_add(id, input(), &mut registry);
        assert_raw_paths(&to_open, &[PathBuf::from("X"), PathBuf::from("X")]);
        assert_eq!(
            groups.groups(),
            &[
                value("g", "S1", "c1", true, &["B"]),
                value("g", "S2", "c2", false, &[]),
                value("demo", "D", "c3", true, &["C"]),
                value("empty", "E", "c4", false, &[]),
                value("other", "O", "c5", true, &["C"]),
            ]
        );
        saved.assert_preserved(&registry, &[false, false, true])?;
    }
    Ok(())
}

#[test]
fn first_nonempty_duplicate_target_named_demo_is_still_normal_add() -> TestResult {
    let mut registry = open_abc()?;
    let saved = SavedRegistry::capture(&registry)?;
    let mut snapshot = initial().groups().to_vec();
    snapshot[0].name = "Demo".into();
    let mut groups = crate::TextTabGroups::new(snapshot);
    let to_open = groups.prepare_add("g", input(), &mut registry);
    assert_raw_paths(&to_open, &[PathBuf::from("X"), PathBuf::from("X")]);
    assert_eq!(
        groups.groups(),
        &[
            value("g", "Demo", "c1", true, &["B", "A", "A", "X", "X"]),
            value("g", "S2", "c2", false, &[]),
            value("demo", "D", "c3", true, &["C"]),
            value("other", "O", "c5", true, &["C"]),
        ]
    );
    saved.assert_preserved(&registry, &[false, false, true])?;
    Ok(())
}
