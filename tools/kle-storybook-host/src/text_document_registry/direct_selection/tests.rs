use super::fixture::{Payload, Records};
use super::{RegisteredContent, RequestedMaterializeError};
use crate::TextDocumentRegistry;
use std::{path::Path, rc::Rc};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const INVALID_SELECTION_SLOT: usize = 3;

#[test]
fn leading_current_directory_is_a_distinct_raw_registry_key() -> TestResult {
    let mut registry = TextDocumentRegistry::new();
    let leading = Path::new("./missing");
    let plain = Path::new("missing");
    assert_ne!(leading, plain);
    Records::push(&mut registry, leading, true, Payload::Unloaded);
    Records::push(&mut registry, plain, false, Payload::Unloaded);
    assert_eq!(registry.first_registered(leading).ok_or("leading")?.slot, 0);
    assert_eq!(registry.first_registered(plain).ok_or("plain")?.slot, 1);
    assert_eq!(registry.paths().collect::<Vec<_>>(), vec![leading, plain]);
    assert_eq!(Records::capture(&registry).active, None);
    assert!(registry.active_host().is_none());
    Ok(())
}

#[test]
fn first_inspect_and_invalid_slot_selection_never_load_or_repair_raw_active() -> TestResult {
    let mut registry = TextDocumentRegistry::new();
    assert_eq!(Path::new("parent/./missing"), Path::new("parent/missing"));
    Records::push(
        &mut registry,
        Path::new("parent/./missing"),
        true,
        Payload::Unloaded,
    );
    Records::push(
        &mut registry,
        Path::new("parent/missing"),
        false,
        Payload::Unloaded,
    );
    Records::active(&mut registry, Some(91));
    assert_inspection_and_selection(&mut registry)
}

fn assert_inspection_and_selection(registry: &mut TextDocumentRegistry) -> TestResult {
    let view = registry
        .first_registered(Path::new("parent/missing"))
        .ok_or("FIRST missing")?;
    assert_eq!(view.slot, 0);
    assert!(matches!(view.content, RegisteredContent::Unloaded));
    let error = registry
        .select_registered_slot(INVALID_SELECTION_SLOT)
        .err()
        .ok_or("invalid slot accepted")?;
    assert_eq!((error.slot, error.len), (INVALID_SELECTION_SLOT, 2));
    assert_eq!(Records::capture(registry).active, Some(91));
    assert_eq!(registry.active_path(), None);
    assert!(registry.active_host().is_none());
    registry.select_registered_slot(0)?;
    assert_eq!(
        registry.active_path().ok_or("selected path")?.as_os_str(),
        Path::new("parent/./missing").as_os_str()
    );
    assert!(registry.active_host().is_none());
    Ok(())
}

#[test]
fn materialize_checks_slot_and_path_before_constructing_host() -> TestResult {
    let mut registry = TextDocumentRegistry::new();
    Records::push(&mut registry, Path::new("missing"), true, Payload::Unloaded);
    let invalid = registry.materialize_requested_text(8, Path::new("missing"), false);
    assert!(
        matches!(invalid, Err(RequestedMaterializeError::InvalidSlot(error)) if error.slot == 8 && error.len == 1)
    );
    let mismatch = registry.materialize_requested_text(0, Path::new("other"), true);
    let Err(RequestedMaterializeError::PathMismatch {
        slot,
        registered,
        requested,
    }) = mismatch
    else {
        return Err("path mismatch lost".into());
    };
    assert_eq!(slot, 0);
    assert_eq!(registered, Path::new("missing"));
    assert_eq!(requested, Path::new("other"));
    let layout = Records::capture(&registry);
    assert_eq!(layout.active, None);
    assert!(layout.slots[0].pinned);
    assert!(matches!(&layout.slots[0].payload, Payload::Unloaded));
    assert_eq!(layout.slots[0].path, registered);
    Ok(())
}

#[test]
fn pure_requested_materialize_preserves_active_recent_and_pin_and_text_noops() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("A.md");
    let alias = directory.path().join(".").join("A.md");
    std::fs::write(&path, b"real disk")?;
    let mut registry = TextDocumentRegistry::new();
    Records::push(&mut registry, &path, true, Payload::Unloaded);
    let identity = registry.records[0].identity;
    Records::active(&mut registry, Some(81));
    Records::recent(&mut registry, &alias, true);
    registry.materialize_requested_text(0, &alias, true)?;
    let materialized_layout = Records::capture(&registry);
    let Payload::Text(materialized) = &materialized_layout.slots[0].payload else {
        return Err("requested materialization did not load text".into());
    };
    assert_eq!(registry.records[0].identity, identity);
    assert_eq!(materialized.document_identity, identity);
    assert_eq!(Records::capture(&registry).active, Some(81));
    assert_eq!(registry.active_path(), None);
    assert_eq!(
        registry.recently_closed().collect::<Vec<_>>(),
        vec![(alias.as_path(), true)]
    );
    assert_eq!(registry.is_pinned(0), Some(true));
    assert_text_noop(&mut registry, &path, &alias)?;
    directory.close()?;
    Ok(())
}

fn assert_text_noop(registry: &mut TextDocumentRegistry, path: &Path, alias: &Path) -> TestResult {
    let before = Records::capture(registry);
    let Payload::Text(host) = &before.slots[0].payload else {
        return Err("missing text".into());
    };
    std::fs::remove_file(path)?;
    registry.materialize_requested_text(0, path, false)?;
    let after = Records::capture(registry);
    let Payload::Text(actual) = &after.slots[0].payload else {
        return Err("lost text".into());
    };
    assert!(Rc::ptr_eq(&host.shared(), &actual.shared()));
    assert!(Rc::ptr_eq(
        &host.effect_error_slot(),
        &actual.effect_error_slot()
    ));
    assert_eq!(actual.state(), host.state());
    assert!(actual.state().read_only);
    assert_eq!(after.slots[0].path.as_os_str(), alias.as_os_str());
    assert_eq!(after.active, Some(81));
    assert_eq!(after.recent, before.recent);
    let mismatch = registry.materialize_requested_text(0, Path::new("wrong"), false);
    assert!(matches!(
        mismatch,
        Err(RequestedMaterializeError::PathMismatch { .. })
    ));
    Ok(())
}

#[test]
fn requested_materialize_failure_keeps_unloaded_content_and_raw_active() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("missing.md");
    let alias = directory.path().join(".").join("missing.md");
    let mut registry = TextDocumentRegistry::new();
    Records::push(&mut registry, &path, true, Payload::Unloaded);
    let identity = registry.records[0].identity;
    Records::active(&mut registry, Some(73));
    let result = registry.materialize_requested_text(0, &alias, false);
    assert!(matches!(
        result,
        Err(RequestedMaterializeError::Host(crate::HostError::Storage(
            crate::StorageError::Io { .. }
        )))
    ));
    let layout = Records::capture(&registry);
    assert_eq!(registry.records[0].identity, identity);
    assert_eq!(layout.active, Some(73));
    assert_eq!(layout.slots[0].path.as_os_str(), path.as_os_str());
    assert!(layout.slots[0].pinned);
    assert!(matches!(&layout.slots[0].payload, Payload::Unloaded));
    assert!(!path.try_exists()?);
    directory.close()?;
    Ok(())
}
