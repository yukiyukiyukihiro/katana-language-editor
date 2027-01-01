#![cfg(test)]

use super::{Error, Rc, RefCell, TestResult};
use crate::WorkspaceAppOwner;
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use crate::workspace_owner::tests::fixture::Fixture;
use std::path::Path;

pub(super) fn original(fixture: &Fixture) -> Result<Payload, Box<dyn Error>> {
    Records::capture(fixture.owner.coordinator.registry_for_owner())
        .slots
        .into_iter()
        .find(|slot| slot.path == fixture.paths[0])
        .map(|slot| slot.payload)
        .ok_or_else(|| "original payload missing".into())
}

pub(super) fn assert_original(
    owner: &Rc<RefCell<WorkspaceAppOwner>>,
    path: &Path,
    original: &Payload,
) -> TestResult {
    let layout = Records::capture(owner.borrow().coordinator.registry_for_owner());
    let slot = layout
        .slots
        .iter()
        .find(|slot| slot.path == path)
        .ok_or("original payload disappeared")?;
    match (original, &slot.payload) {
        (Payload::Text(expected), Payload::Text(actual)) => {
            assert!(Rc::ptr_eq(&expected.shared(), &actual.shared()));
        }
        _ => return Err("original typed payload was not retained".into()),
    }
    Ok(())
}

pub(super) fn assert_persisted(owner: &Rc<RefCell<WorkspaceAppOwner>>, root: &Path) -> TestResult {
    let state = owner.borrow().context.store.workspace_state_path(root)?;
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(state)?)?;
    assert_eq!(saved["groups"][0]["name"], "advanced");
    Ok(())
}
