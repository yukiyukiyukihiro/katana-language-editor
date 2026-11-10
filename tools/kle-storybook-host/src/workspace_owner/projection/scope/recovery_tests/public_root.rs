use super::*;
use crate::{FunctionalEditorHost, WorkspaceLeaseProvider};
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot;

#[path = "public_root/fixture.rs"]
mod fixture;
use fixture::RootCase;

#[test]
fn gh_root_01_public_root_retains_real_file_host_gutter_contract() -> TestResult {
    let mut root = RootCase::new(false)?;
    root.send(text(vec![gutter(0)]))?;
    assert_eq!(
        root.pending()?.alignment,
        TextSurfaceScrollAlignment::Center
    );
    root.sync()?;
    root.assert_file_unchanged()?;
    Ok(())
}

#[test]
fn gh_root_02_public_lease_accepts_host_ack_contract_without_file_mutation() -> TestResult {
    let mut root = RootCase::new(false)?;
    root.send(text(vec![gutter(0)]))?;
    root.sync()?;
    root.send(text(vec![RootCase::ack(root.pending()?.token)]))?;
    assert!(
        root.host()?
            .shared()
            .borrow()
            .search_navigation
            .pending()
            .is_none()
    );
    root.sync()?;
    root.assert_file_unchanged()?;
    Ok(())
}

#[test]
fn gh_root_03_reprojection_preserves_request_token() -> TestResult {
    let mut root = RootCase::new(false)?;
    root.send(text(vec![gutter(0)]))?;
    let request = root.pending()?;
    root.sync()?;
    root.sync()?;
    assert_eq!(root.pending()?, request);
    root.assert_file_unchanged()?;
    Ok(())
}

#[test]
fn gh_root_04_same_root_document_switch_has_process_unique_intents() -> TestResult {
    let mut root = RootCase::new(false)?;
    root.send(text(vec![gutter(0)]))?;
    let first = root.pending()?.token;
    let other = root.case.directory.path().join("b.md");
    std::fs::write(&other, "other")?;
    support::select(&root.case, &other)?;
    root.sync()?;
    root.send(text(vec![gutter(0)]))?;
    assert_ne!(root.pending()?.token, first);
    root.assert_file_unchanged()?;
    Ok(())
}

#[test]
fn gh_root_05_typed_rejection_contract_finishes_without_retry() -> TestResult {
    let mut root = RootCase::new(false)?;
    root.send(text(vec![gutter(usize::MAX)]))?;
    root.sync()?;
    let token = root.pending()?.token;
    root.send(text(vec![TextSurfaceEvent::ScrollRequestRejected {
        token,
        reason: TextSurfaceScrollRequestRejection::LogicalRowNotFound,
    }]))?;
    root.sync()?;
    assert!(
        root.host()?
            .shared()
            .borrow()
            .search_navigation
            .pending()
            .is_none()
    );
    root.assert_file_unchanged()?;
    Ok(())
}

#[test]
fn gh_root_06_readonly_root_navigation_preserves_file_and_notice() -> TestResult {
    let mut root = RootCase::new(true)?;
    let before = root.host()?.state();
    root.send(text(vec![gutter(0)]))?;
    root.sync()?;
    root.send(text(vec![RootCase::ack(root.pending()?.token)]))?;
    assert_eq!(root.host()?.state(), before);
    assert_eq!(
        root.host()?.last_effect_error().as_deref(),
        Some("existing notice")
    );
    root.assert_file_unchanged()?;
    Ok(())
}

#[test]
fn gh_root_07_binding_reentry_discards_only_previous_binding_request() -> TestResult {
    let mut root = RootCase::new(false)?;
    root.send(text(vec![gutter(0)]))?;
    let token = root.pending()?.token;
    let other = root.case.directory.path().join("b.md");
    std::fs::write(&other, "other")?;
    support::select(&root.case, &other)?;
    support::select(&root.case, &root.case.directory.path().join("a.md"))?;
    root.sync()?;
    root.host()?
        .shared()
        .borrow()
        .search_navigation
        .assert_no_pending_terminal();
    root.send(text(vec![gutter(0)]))?;
    assert_ne!(root.pending()?.token, token);
    root.assert_file_unchanged()?;
    Ok(())
}

#[test]
fn gh_root_08_stale_response_is_recovered_on_next_current_lease() -> TestResult {
    let mut root = RootCase::new(false)?;
    root.send(text(vec![gutter(0)]))?;
    root.sync()?;
    let request = root.pending()?;
    let response = root.effect(text(vec![RootCase::ack(request.token.clone())]))?;
    root.sync()?;
    response
        .consume_once()
        .map_err(|error| format!("{error:?}"))?;
    assert_eq!(root.pending()?, request);
    root.sync()?;
    root.host()?
        .shared()
        .borrow()
        .search_navigation
        .assert_no_pending_terminal();
    root.assert_file_unchanged()?;
    Ok(())
}
