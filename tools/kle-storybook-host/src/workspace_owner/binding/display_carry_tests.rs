#![cfg(test)]

use super::WorkspaceOwnerFault;
use crate::workspace_owner::tests::fixture::Fixture;
use crate::{GroupLifecycleAction, WorkspaceAppOwner, WorkspaceLeaseProvider};
use katana_language_editor::HostProjectionProvider;
use std::{cell::RefCell, rc::Rc};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn binding_fault_before_attribute_clears_display_carry() -> TestResult {
    let fixture = Fixture::new(Some(0), false)?;
    let owner = Rc::new(RefCell::new(fixture.owner));
    let mut provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
    let _lease = provider
        .retain_lease()
        .map_err(|error| format!("lease: {error:?}"))?;
    let session = owner
        .borrow()
        .projection
        .retained_tabs
        .clone()
        .ok_or("session")?;
    let updated = owner.borrow_mut().apply_group_lifecycle(rename("first"))?;
    updated.binding_epoch?;
    assert!(!updated.outcome?.has_failed());
    assert!(session.eligible_display_carry());
    assert_fault_rejects(&owner)?;
    assert!(!session.eligible_display_carry());
    Ok(())
}

fn assert_fault_rejects(owner: &Rc<RefCell<WorkspaceAppOwner>>) -> TestResult {
    let mut owner = owner.borrow_mut();
    owner.coordinator.owner_binding.fault = Some(WorkspaceOwnerFault::EpochOverflow);
    assert!(matches!(
        owner.apply_group_lifecycle(rename("must not apply")),
        Err(WorkspaceOwnerFault::EpochOverflow)
    ));
    assert_eq!(owner.view().groups.groups()[0].name, "first");
    Ok(())
}

fn rename(name: &str) -> GroupLifecycleAction {
    GroupLifecycleAction::Rename {
        id: "g".into(),
        name: name.into(),
    }
}
