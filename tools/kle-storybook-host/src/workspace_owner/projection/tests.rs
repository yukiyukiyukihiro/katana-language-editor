use super::{WorkspaceLeaseProvider, WorkspaceProjectionError};
use fixture::Fixture;
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootFactory;
use std::{cell::RefCell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;
pub(super) mod fixture;
const TEXT_SLOT: usize = 0;
const UNLOADED_SLOT: usize = 1;
const INVALID_RAW_INDEX: usize = 91;
const HOST_LATEST_REVISION: u64 = 41;

#[test]
fn d2_global_revision_uses_host_max_and_overflow_is_unchanged() -> TestResult {
    let fixture = Fixture::new(Some(TEXT_SLOT))?;
    let mut owner = fixture.owner;
    let host = owner.coordinator.active_host().ok_or("host")?.clone();
    host.shared().borrow_mut().latest_projection_revision = HOST_LATEST_REVISION;
    assert_eq!(
        owner.allocate_workspace_projection()?,
        HOST_LATEST_REVISION + 1
    );
    host.shared().borrow_mut().latest_projection_revision = u64::MAX;
    let previous = owner.projection.revision;
    assert!(matches!(
        owner.allocate_workspace_projection(),
        Err(WorkspaceProjectionError::RevisionOverflow)
    ));
    assert_eq!(owner.projection.revision, previous);
    assert_eq!(host.shared().borrow().latest_projection_revision, u64::MAX);
    Ok(())
}

#[test]
fn d2_nontext_four_states_retain_real_root_without_loading_or_raw_correction() -> TestResult {
    for raw in [
        None,
        Some(TEXT_SLOT),
        Some(UNLOADED_SLOT),
        Some(INVALID_RAW_INDEX),
    ] {
        let fixture = Fixture::new(raw)?;
        let disk = fixture.disk()?;
        let owner = Rc::new(RefCell::new(fixture.owner));
        let mut provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
        let lease = provider.retain_lease().map_err(|e| format!("{e:?}"))?;
        let root = EguiTextCommandSurfaceRootFactory::new().retain_with_lease(lease);
        assert!(root.is_ok());
        assert_eq!(owner.borrow().view().raw_active_index, raw);
        for (host, before) in fixture.hosts.iter().zip(&fixture.before) {
            assert_eq!(host.state(), *before);
            assert_eq!(host.last_effect_error().as_deref(), Some("existing notice"));
        }
        for (path, bytes) in &disk {
            assert_eq!(&std::fs::read(path)?, bytes);
        }
    }
    Ok(())
}

#[test]
fn d2_empty_presentation_is_disabled_without_old_text_or_chrome() {
    let presentation = super::empty::presentation();
    assert_eq!(
        presentation
            .text_state_id
            .as_ref()
            .map(|state_id| state_id.as_str()),
        Some(crate::projection::ROOT_ID)
    );
    assert!(presentation.text.value.is_empty());
    assert!(presentation.text.readonly && presentation.text.disabled);
    assert!(!presentation.text.ime_enabled);
    assert!(presentation.toolbar.is_none() && presentation.search.is_none());
    assert!(presentation.floating.is_none() && presentation.context_menu.is_none());
}

#[test]
fn d2_provider_borrow_fault_does_not_panic_or_allocate() -> TestResult {
    let fixture = Fixture::new(Some(TEXT_SLOT))?;
    let owner = Rc::new(RefCell::new(fixture.owner));
    let mut provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
    let borrowed = owner.borrow_mut();
    assert!(matches!(
        provider.retain_lease(),
        Err(
            katana_language_editor::HostProjectionProviderError::Provider(
                WorkspaceProjectionError::OwnerBorrow
            )
        )
    ));
    assert_eq!(borrowed.projection.revision, 0);
    Ok(())
}

#[test]
fn d2_shared_applier_host_borrow_returns_typed_error_without_touching_notice() -> TestResult {
    let fixture = Fixture::new(Some(TEXT_SLOT))?;
    let host = &fixture.hosts[TEXT_SLOT];
    let shared = host.shared();
    let borrowed = shared.borrow();
    let batch = crate::event_batch::EventBatch {
        text: Vec::new(),
        toolbar: Vec::new(),
        search: Vec::new(),
    };
    assert!(matches!(
        crate::effects::HostEffectApplier::apply_batch(
            &shared,
            borrowed.snapshot().revision(),
            borrowed.latest_projection_revision,
            batch
        ),
        Err(crate::HostError::StateBorrowConflict)
    ));
    assert_eq!(host.last_effect_error().as_deref(), Some("existing notice"));
    Ok(())
}
