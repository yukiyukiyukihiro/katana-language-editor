#![cfg(test)]

use crate::workspace_owner::tests::fixture::Fixture;
use crate::{GroupLifecycleAction, WorkspaceLeaseProvider};
use katana_language_editor::HostProjectionProvider;
use std::{cell::RefCell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn recolor_aba_does_not_restore_the_original_generation() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let before = fixture.owner.tab_mutation_key();
    let first = fixture.owner.tab_model_generation();
    recolor(&mut fixture, "#445566")?;
    let second = fixture.owner.tab_model_generation();
    assert_ne!(second, first);
    recolor(&mut fixture, "#112233")?;
    assert_eq!(fixture.owner.tab_mutation_key(), before);
    assert_ne!(fixture.owner.tab_model_generation(), first);
    assert_ne!(fixture.owner.tab_model_generation(), second);
    Ok(())
}

#[test]
fn unchanged_and_unknown_group_operations_preserve_generation() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let before = fixture.owner.tab_mutation_key();
    let generation = fixture.owner.tab_model_generation();
    recolor(&mut fixture, "#112233")?;
    let missing = fixture
        .owner
        .apply_group_lifecycle(GroupLifecycleAction::Recolor {
            id: "missing".into(),
            color_hex: "#445566".into(),
        })?;
    missing.binding_epoch?;
    assert!(!missing.outcome?.has_failed());
    assert_eq!(fixture.owner.tab_mutation_key(), before);
    assert_eq!(fixture.owner.tab_model_generation(), generation);
    Ok(())
}

#[test]
fn rejected_same_position_reorder_preserves_generation() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let before = fixture.owner.tab_mutation_key();
    let generation = fixture.owner.tab_model_generation();
    let rejected = fixture.owner.apply_document_reorder(99, 99, None)?;
    rejected.binding_epoch?;
    assert!(matches!(
        rejected.outcome,
        Err(crate::TextReorderError::InvalidSamePosition {
            from: 99,
            to: 99,
            len: 3,
        })
    ));
    assert_eq!(fixture.owner.tab_mutation_key(), before);
    assert_eq!(fixture.owner.tab_model_generation(), generation);
    Ok(())
}

#[test]
fn raw_unloaded_record_reorder_aba_changes_generation() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let before = fixture.owner.tab_mutation_key();
    let generation = fixture.owner.tab_model_generation();
    let first = fixture.owner.apply_document_reorder(1, 3, None)?;
    first.binding_epoch?;
    first.outcome?;
    assert_ne!(fixture.owner.tab_mutation_key(), before);
    assert_ne!(fixture.owner.tab_model_generation(), generation);
    let second_generation = fixture.owner.tab_model_generation();
    let restored = fixture.owner.apply_document_reorder(2, 1, None)?;
    restored.binding_epoch?;
    restored.outcome?;
    assert_eq!(fixture.owner.tab_mutation_key(), before);
    assert_ne!(fixture.owner.tab_model_generation(), generation);
    assert_ne!(fixture.owner.tab_model_generation(), second_generation);
    Ok(())
}

#[test]
fn failed_save_still_records_the_applied_memory_change() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let settings = fixture.directory.path().join("settings.json");
    let original = fixture.directory.path().join("settings.before.json");
    std::fs::rename(&settings, &original)?;
    std::fs::create_dir(&settings)?;
    let generation = fixture.owner.tab_model_generation();
    let report = fixture
        .owner
        .apply_group_lifecycle(GroupLifecycleAction::Recolor {
            id: "g".into(),
            color_hex: "#445566".into(),
        })?;
    report.binding_epoch?;
    assert!(report.outcome?.has_failed());
    assert_eq!(fixture.owner.view().groups.groups()[0].color_hex, "#445566");
    assert_ne!(fixture.owner.tab_model_generation(), generation);
    assert!(settings.is_dir());
    assert!(original.is_file());
    Ok(())
}

#[test]
fn projection_issuance_alone_does_not_change_model_generation() -> TestResult {
    let fixture = Fixture::new(Some(0), false)?;
    let generation = fixture.owner.tab_model_generation();
    let owner = Rc::new(RefCell::new(fixture.owner));
    let mut provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
    provider
        .retain_lease()
        .map_err(|error| format!("{error:?}"))?;
    provider
        .synchronize_lease()
        .map_err(|error| format!("{error:?}"))?;
    assert_eq!(owner.borrow().tab_model_generation(), generation);
    Ok(())
}

#[test]
fn active_selection_aba_does_not_reuse_generation() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let before = fixture.owner.tab_mutation_key();
    let generation = fixture.owner.tab_model_generation();
    fixture.foreground(2)?;
    assert_eq!(fixture.owner.view().raw_active_index, Some(2));
    assert_ne!(fixture.owner.tab_model_generation(), generation);
    let selected_generation = fixture.owner.tab_model_generation();
    fixture.foreground(0)?;
    assert_eq!(fixture.owner.tab_mutation_key(), before);
    assert_ne!(fixture.owner.tab_model_generation(), generation);
    assert_ne!(fixture.owner.tab_model_generation(), selected_generation);
    Ok(())
}

fn recolor(fixture: &mut Fixture, color: &str) -> TestResult {
    let report = fixture
        .owner
        .apply_group_lifecycle(GroupLifecycleAction::Recolor {
            id: "g".into(),
            color_hex: color.into(),
        })?;
    report.binding_epoch?;
    assert!(!report.outcome?.has_failed());
    Ok(())
}
