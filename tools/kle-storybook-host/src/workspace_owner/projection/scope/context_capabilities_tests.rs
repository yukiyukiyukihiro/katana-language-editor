#[path = "context_capabilities_tests/fixture.rs"]
mod fixture;

use crate::SelectionIntent;
use fixture::{Fixture, TestResult};
use katana_ui_core::egui::text_command_surface::KucContextMenuEnabledResolverError;

const INGEST_CLIPBOARD: &str = "ingest_clipboard";

#[test]
fn unknown_item_uses_static_value_without_borrowing_owner() -> TestResult {
    let fixture = Fixture::new()?;
    let mut resolve = fixture.resolver();

    {
        let _owner_borrow = fixture.owner.borrow_mut();
        assert_eq!(resolve("unknown", true), Ok(true));
        assert_eq!(resolve("unknown", false), Ok(false));
    }
    assert!(
        fixture
            .host
            .shared()
            .borrow()
            .clipboard
            .backend_is_uninitialized()
    );
    Ok(())
}

#[test]
fn unconfigured_active_clipboard_probe_is_false() -> TestResult {
    let fixture = Fixture::new()?;
    let mut resolve = fixture.resolver();

    assert_eq!(resolve(INGEST_CLIPBOARD, true), Ok(false));
    assert!(
        fixture
            .host
            .shared()
            .borrow()
            .clipboard
            .backend_is_uninitialized()
    );
    Ok(())
}

#[test]
fn owner_borrow_conflict_is_rejected_before_clipboard_access() -> TestResult {
    let fixture = Fixture::new()?;
    let _owner_borrow = fixture.owner.borrow_mut();
    let mut resolve = fixture.resolver();

    assert_eq!(
        resolve(INGEST_CLIPBOARD, false),
        Err(KucContextMenuEnabledResolverError)
    );
    assert!(
        fixture
            .host
            .shared()
            .borrow()
            .clipboard
            .backend_is_uninitialized()
    );
    Ok(())
}

#[test]
fn stale_projection_is_rejected_before_clipboard_access() -> TestResult {
    let fixture = Fixture::new()?;
    fixture
        .host
        .shared()
        .borrow_mut()
        .latest_projection_revision = 1;
    let mut resolve = fixture.resolver();

    assert_eq!(
        resolve(INGEST_CLIPBOARD, false),
        Err(KucContextMenuEnabledResolverError)
    );
    assert!(
        fixture
            .host
            .shared()
            .borrow()
            .clipboard
            .backend_is_uninitialized()
    );
    Ok(())
}

#[test]
fn active_host_change_rejects_old_scope_before_old_host_clipboard_access() -> TestResult {
    let fixture = Fixture::new()?;
    fixture
        .owner
        .try_borrow_mut()?
        .select_document(
            &fixture._directory.path().join("second.md"),
            SelectionIntent::Foreground,
        )?
        .binding_epoch?;
    let mut resolve = fixture.resolver();

    assert_eq!(
        resolve(INGEST_CLIPBOARD, false),
        Err(KucContextMenuEnabledResolverError)
    );
    assert!(
        fixture
            .host
            .shared()
            .borrow()
            .clipboard
            .backend_is_uninitialized()
    );
    Ok(())
}

#[test]
fn expired_owner_is_rejected_without_a_static_fallback() -> TestResult {
    let Fixture {
        owner, host, scope, ..
    } = Fixture::new()?;
    drop(owner);
    let mut resolve = scope.context_menu_enabled_resolver(host.state().revision, 0);

    assert_eq!(
        resolve(INGEST_CLIPBOARD, true),
        Err(KucContextMenuEnabledResolverError)
    );
    assert!(host.shared().borrow().clipboard.backend_is_uninitialized());
    Ok(())
}
