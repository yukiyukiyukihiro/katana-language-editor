use super::{
    TestResult,
    close_cases::BASE,
    fixture::{C_SLOT, D_SLOT, Fixture},
    save_expectations,
};
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use crate::{
    CallerOwnedDocuments, TextDocumentRegistry, TextTabGroup, TextTabGroups,
    WorkspaceNavigationCoordinator,
};
use serde_json::{Value, json};
use std::fs;

pub(super) fn prepared(policy: Option<bool>) -> TestResult<Fixture> {
    let mut f = Fixture::new(Some(0), true)?;
    reorder_fixture(&mut f)?;
    enqueue(&mut f)?;
    set_groups(&mut f);
    f.owner.request_close_document(1)?.binding_epoch?;
    set_documents(&mut f, policy)?;
    f.expected.slots = BASE;
    f.expected.raw = Some(1);
    f.expected.pending = &[C_SLOT, D_SLOT];
    f.unchanged_hosts()?;
    assert_eq!(f.owner.view().pending_close_confirm, Some(1));
    assert_eq!(f.epoch()?, 0);
    Ok(f)
}

fn enqueue(f: &mut Fixture) -> TestResult {
    let dispatch = f.owner.add_group_and_open(
        "g",
        vec![
            f.directory.path().join("queue-primer.md"),
            f.paths[C_SLOT].clone(),
            f.paths[D_SLOT].clone(),
        ],
    )?;
    dispatch.binding_epoch?;
    assert!(matches!(
        dispatch
            .outcome
            .first
            .ok_or("missing primer outcome")?
            .outcome,
        crate::DocumentSelectionOutcome::ForegroundLoadFailed(_)
    ));
    save_expectations::report(&dispatch.outcome.save_before_open?, false, None);
    Ok(())
}

fn set_groups(f: &mut Fixture) {
    f.owner.context.groups = TextTabGroups::new(vec![TextTabGroup {
        id: "g".into(),
        name: "Group".into(),
        color_hex: "#112233".into(),
        collapsed: false,
        members: vec![
            f.paths[0].display().to_string(),
            f.paths[2].display().to_string(),
        ],
    }]);
}

fn reorder_fixture(f: &mut Fixture) -> TestResult {
    let layout = Records::capture(f.owner.coordinator.registry_for_owner());
    let mut registry = TextDocumentRegistry::new();
    for &(index, pinned, loaded) in BASE {
        let payload = layout.slots[index].payload.clone();
        assert_eq!(matches!(&payload, Payload::Text(_)), loaded);
        Records::push(&mut registry, &f.paths[index], pinned, payload);
    }
    Records::active(&mut registry, Some(1));
    f.owner.coordinator = WorkspaceNavigationCoordinator::owner_test_registry(registry);
    f.owner.coordinator.seed_owner_binding();
    Ok(())
}

pub(super) fn behavior(policy: Option<bool>) -> Value {
    match policy {
        Some(value) => json!({"confirm_close_dirty_tab":value}),
        None => json!({}),
    }
}

fn set_documents(f: &mut Fixture, policy: Option<bool>) -> TestResult {
    let settings = save_expectations::settings(
        f,
        &[],
        Some(super::close_cases::INVALID_INDEX),
        behavior(policy),
    );
    let global = save_expectations::global(f, false);
    f.owner.context.documents =
        CallerOwnedDocuments::try_from_complete_documents(settings.clone(), global.clone())?;
    fs::write(
        f.directory.path().join("settings.json"),
        serde_json::to_vec(&settings)?,
    )?;
    fs::write(
        f.directory.path().join("global.json"),
        serde_json::to_vec(&global)?,
    )?;
    let session = f
        .owner
        .context
        .store
        .workspace_state_path(f.directory.path())?;
    fs::write(session, b"session baseline\n")?;
    Ok(())
}
