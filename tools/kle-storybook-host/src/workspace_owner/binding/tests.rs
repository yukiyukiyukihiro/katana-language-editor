use super::{BindingClock, HostIdentity, WorkspaceOwnerFault};
use crate::{FunctionalEditorHost, TextDocumentRegistry};
use std::{error::Error, fs};

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn either_rc_identity_difference_invalidates_existing_path_binding() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("real.md");
    fs::write(&path, "same disk")?;
    let a = FunctionalEditorHost::with_file(&path, false)?;
    let b = FunctionalEditorHost::with_file(&path, false)?;
    let original = HostIdentity::new(&a);
    let other = HostIdentity::new(&b);
    let changed_state = HostIdentity {
        document: original.document,
        state: other.state.clone(),
        error: original.error.clone(),
    };
    let changed_error = HostIdentity {
        document: original.document,
        state: original.state.clone(),
        error: other.error.clone(),
    };
    assert!(!original.same(&changed_state));
    assert!(!original.same(&changed_error));
    assert!(original.same(&HostIdentity::new(&a.clone())));
    Ok(())
}

#[test]
fn epoch_overflow_is_sticky_and_cannot_accept_old_binding() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("real.md");
    fs::write(&path, "real disk")?;
    let mut registry = TextDocumentRegistry::new();
    let mut clock = BindingClock {
        epoch: u64::MAX,
        ..Default::default()
    };
    registry.activate_text(&path, false)?;
    clock.observe(&registry);
    assert_eq!(clock.epoch(), Err(WorkspaceOwnerFault::EpochOverflow));
    registry.force_close(0);
    clock.observe(&registry);
    assert_eq!(clock.epoch(), Err(WorkspaceOwnerFault::EpochOverflow));
    assert_eq!(fs::read_to_string(path)?, "real disk");
    super::owner_overflow::owner_overflow_rejects_without_mutation()?;
    Ok(())
}

#[test]
fn duplicate_unloaded_paths_have_different_navigation_bindings() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("missing.md");
    let mut registry = TextDocumentRegistry::new();
    registry.bootstrap_push(&path, false, false, false)?;
    registry.bootstrap_push(&path, false, false, false)?;
    assert_eq!(registry.bootstrap_active(Some(0)), Some(0));
    let mut clock = BindingClock::seeded(&registry);
    let first = clock.binding.clone();
    registry.select_registered_slot(1)?;
    clock.observe(&registry);
    assert_eq!(clock.epoch()?, 1);
    assert!(!clock.binding.same(&first));
    registry.select_registered_slot(1)?;
    clock.observe(&registry);
    assert_eq!(clock.epoch()?, 1);
    assert!(!path.exists());
    Ok(())
}

#[test]
fn unloaded_close_recreate_is_not_same_binding_without_intermediate_observation() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("missing.md");
    let mut registry = TextDocumentRegistry::new();
    registry.append_unloaded(&path);
    registry.select_registered_slot(0)?;
    let mut clock = BindingClock::seeded(&registry);
    let original = clock.binding.clone();
    assert_eq!(registry.force_close(0), Some(path.clone()));
    registry.append_unloaded(&path);
    registry.select_registered_slot(0)?;
    clock.observe(&registry);
    assert_eq!(clock.epoch()?, 1);
    assert!(!clock.binding.same(&original));
    assert!(!path.exists());
    Ok(())
}

#[test]
fn pin_reorder_preserves_unloaded_document_binding() -> TestResult {
    let directory = tempfile::tempdir()?;
    let first = directory.path().join("first.md");
    let second = directory.path().join("second.md");
    let mut registry = TextDocumentRegistry::new();
    registry.append_unloaded(&first);
    registry.append_unloaded(&second);
    registry.select_registered_slot(1)?;
    let mut clock = BindingClock::seeded(&registry);
    let original = clock.binding.clone();
    assert_eq!(registry.toggle_pin(1), Some(true));
    assert_eq!(registry.owner_raw_active().0, Some(0));
    clock.observe(&registry);
    assert_eq!(clock.epoch()?, 0);
    assert!(clock.binding.same(&original));
    assert!(!first.exists() && !second.exists());
    Ok(())
}

#[test]
fn loaded_records_sharing_host_rcs_still_have_distinct_bindings() -> TestResult {
    use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("shared.md");
    fs::write(&path, "shared document")?;
    let host = FunctionalEditorHost::with_file(&path, false)?;
    let mut registry = TextDocumentRegistry::new();
    Records::push(&mut registry, &path, false, Payload::Text(host.clone()));
    Records::push(&mut registry, &path, false, Payload::Text(host.clone()));
    registry.select_registered_slot(0)?;
    let first_id = registry.owner_active_identity().ok_or("first identity")?;
    let mut clock = BindingClock::seeded(&registry);
    let original = clock.binding.clone();
    registry.select_registered_slot(1)?;
    let second_id = registry.owner_active_identity().ok_or("second identity")?;
    assert_ne!(first_id, second_id);
    assert!(std::rc::Rc::ptr_eq(
        &host.shared(),
        &registry.active_host().ok_or("active host")?.shared()
    ));
    clock.observe(&registry);
    assert_eq!(clock.epoch()?, 1);
    assert!(!clock.binding.same(&original));
    clock.observe(&registry);
    assert_eq!(clock.epoch()?, 1);
    assert_eq!(fs::read_to_string(path)?, "shared document");
    Ok(())
}
