use super::{ObservedFrame, host_state, host_state::HostState};
use crate::host_types::StorybookHost;
use kle_storybook_host::WorkspaceAppOwner;
use std::{cell::RefCell, rc::Rc};

pub(in crate::functional_input) struct ObservationFence {
    owner: Rc<RefCell<WorkspaceAppOwner>>,
    context: egui::Context,
    epoch: (u64, u64, usize),
    owner_state: HostState,
}

impl<T> ObservedFrame<T> {
    pub(in crate::functional_input) fn observation_fence(
        &self,
        host: &StorybookHost,
    ) -> Result<ObservationFence, super::InputFailure> {
        self.validate_binding(host)?;
        let context = host
            .functional_context()
            .map_err(super::InputFailure::Run)?;
        Ok(ObservationFence {
            owner: Rc::clone(&self.owner),
            epoch: super::observation_epoch(&context),
            context,
            owner_state: self.observations.after.clone(),
        })
    }
}

impl ObservationFence {
    pub(in crate::functional_input) fn validate(
        &self,
        host: &StorybookHost,
    ) -> Result<(), super::InputFailure> {
        let workspace = host
            .workspace
            .as_ref()
            .ok_or(super::InputFailure::MissingRoot)?;
        let context = host
            .functional_context()
            .map_err(super::InputFailure::Run)?;
        if !Rc::ptr_eq(&workspace.owner, &self.owner) || context != self.context {
            return Err(super::InputFailure::Observation(
                "foreign or stale media frame",
            ));
        }
        if super::observation_epoch(&context) != self.epoch {
            return Err(super::InputFailure::MultipleRootPasses);
        }
        if host_state::capture(&self.owner)? != self.owner_state {
            return Err(super::InputFailure::Observation(
                "host state changed after observed frame",
            ));
        }
        Ok(())
    }
}
