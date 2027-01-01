use super::{Case, TestResult};
use crate::{FunctionalEditorHost, WorkspaceBindingStamp};
use std::{path::PathBuf, rc::Rc};
use uuid::Uuid;

struct PinBindingSnapshot {
    identity: Uuid,
    path: PathBuf,
    host: FunctionalEditorHost,
    stamp: WorkspaceBindingStamp,
    epoch: u64,
}

pub(super) fn advance_pin_preserving_binding(case: &mut Case) -> TestResult {
    let before = PinBindingSnapshot::capture(case)?;
    assert_eq!(before.epoch, 0);
    case.advance_workspace_update()?;
    before.assert_matches(case)
}

impl PinBindingSnapshot {
    fn capture(case: &Case) -> TestResult<Self> {
        let owner = case.owner.borrow();
        let registry = owner.coordinator.registry_for_owner();
        let identity = registry
            .owner_active_identity()
            .ok_or("active identity missing")?;
        let (path, host) = registry
            .owner_active_record()
            .ok_or("active record missing")?;
        Ok(Self {
            identity,
            path: path.to_owned(),
            host: host.ok_or("active host missing")?.clone(),
            stamp: owner.binding_stamp()?,
            epoch: owner.view().binding_epoch?,
        })
    }

    fn assert_matches(&self, case: &Case) -> TestResult {
        let actual = Self::capture(case)?;
        assert_eq!(actual.identity, self.identity);
        assert_eq!(actual.path, self.path);
        assert_eq!(actual.epoch, self.epoch);
        assert!(Rc::ptr_eq(&actual.host.shared(), &self.host.shared()));
        assert!(Rc::ptr_eq(
            &actual.host.effect_error_slot(),
            &self.host.effect_error_slot()
        ));
        assert!(case.owner.borrow().accepts_binding(&self.stamp)?);
        Ok(())
    }
}
