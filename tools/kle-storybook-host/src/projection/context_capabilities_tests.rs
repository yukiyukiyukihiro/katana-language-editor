use crate::{FunctionalEditorHost, host::HostError, projection::LeaseFactory};
use katana_ui_core::egui::text_command_surface::KucContextMenuEnabledResolverError;

const INGEST_CLIPBOARD: &str = "ingest_clipboard";

#[test]
fn issuing_lease_does_not_probe_an_enabled_system_clipboard() -> Result<(), HostError> {
    for readonly in [false, true] {
        let host = FunctionalEditorHost::with_document("text", readonly)?.with_system_clipboard();
        let before = host.state();
        let shared = host.shared();
        assert!(shared.borrow().clipboard.backend_is_uninitialized());
        let _lease = crate::projection::LeaseFactory::new(&host).issue(1)?;
        assert!(shared.borrow().clipboard.backend_is_uninitialized());
        assert_eq!(host.state(), before);
    }
    Ok(())
}

#[test]
fn unknown_item_returns_static_value_without_borrowing_state() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("text", false)?;
    let state = host.shared();
    let mut resolve = LeaseFactory::context_menu_enabled_resolver(&state, None, 1, 0);

    {
        let _borrow = state.borrow_mut();
        assert_eq!(resolve("unknown", true), Ok(true));
        assert_eq!(resolve("unknown", false), Ok(false));
    }
    assert!(state.borrow().clipboard.backend_is_uninitialized());
    Ok(())
}

#[test]
fn unconfigured_clipboard_without_image_payload_is_false() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("text", false)?;
    let before = host.state();
    let state = host.shared();
    let mut resolve = LeaseFactory::context_menu_enabled_resolver(&state, None, 1, 0);

    assert_eq!(resolve(INGEST_CLIPBOARD, true), Ok(false));
    assert_eq!(host.state(), before);
    assert!(state.borrow().clipboard.backend_is_uninitialized());
    Ok(())
}

#[test]
fn stale_snapshot_is_rejected_before_clipboard_backend_initialization() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("text", false)?;
    let state = host.shared();
    let mut resolve = LeaseFactory::context_menu_enabled_resolver(&state, None, 0, 0);

    assert_eq!(
        resolve(INGEST_CLIPBOARD, false),
        Err(KucContextMenuEnabledResolverError)
    );
    assert!(state.borrow().clipboard.backend_is_uninitialized());
    Ok(())
}

#[test]
fn stale_projection_is_rejected_before_clipboard_backend_initialization() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("text", false)?;
    let state = host.shared();
    state.borrow_mut().latest_projection_revision = 1;
    let mut resolve = LeaseFactory::context_menu_enabled_resolver(&state, None, 1, 0);

    assert_eq!(
        resolve(INGEST_CLIPBOARD, false),
        Err(KucContextMenuEnabledResolverError)
    );
    assert!(state.borrow().clipboard.backend_is_uninitialized());
    Ok(())
}

#[test]
fn state_borrow_conflict_is_rejected_before_clipboard_backend_initialization()
-> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("text", false)?;
    let state = host.shared();
    let _borrow = state.borrow();
    let mut resolve = LeaseFactory::context_menu_enabled_resolver(&state, None, 1, 0);

    assert_eq!(
        resolve(INGEST_CLIPBOARD, false),
        Err(KucContextMenuEnabledResolverError)
    );
    Ok(())
}

#[test]
fn expired_host_is_rejected_without_a_static_fallback() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("text", false)?;
    let state = host.shared();
    let mut resolve = LeaseFactory::context_menu_enabled_resolver(&state, None, 1, 0);
    drop(state);
    drop(host);

    assert_eq!(
        resolve(INGEST_CLIPBOARD, true),
        Err(KucContextMenuEnabledResolverError)
    );
    Ok(())
}
