use crate::host::State;
use crate::{FunctionalEditorHost, TextDocumentRegistry};
#[cfg(test)]
#[path = "binding/display_carry_tests.rs"]
mod display_carry_tests;
use std::{
    cell::RefCell,
    path::PathBuf,
    rc::{Rc, Weak},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum WorkspaceOwnerFault {
    #[error("queued tab operation no longer belongs to the current projection")]
    TabProjectionChanged,
    #[error("workspace binding epoch overflow; owner mutations are disabled")]
    EpochOverflow,
}

#[derive(Clone)]
struct HostIdentity {
    document: uuid::Uuid,
    state: Weak<RefCell<State>>,
    error: Weak<RefCell<Option<String>>>,
}

impl HostIdentity {
    fn new(host: &FunctionalEditorHost) -> Self {
        Self {
            document: host.document_identity,
            state: Rc::downgrade(&host.shared()),
            error: Rc::downgrade(&host.effect_error_slot()),
        }
    }

    fn same(&self, other: &Self) -> bool {
        self.document == other.document
            && self.state.ptr_eq(&other.state)
            && self.error.ptr_eq(&other.error)
    }
}

#[derive(Clone, Default)]
enum ActiveBinding {
    #[default]
    None,
    InvalidRaw(usize),
    Unloaded(PathBuf, uuid::Uuid),
    Text(PathBuf, HostIdentity),
}

impl ActiveBinding {
    fn capture(registry: &TextDocumentRegistry) -> Self {
        let (raw, len) = registry.owner_raw_active();
        let Some(index) = raw else { return Self::None };
        if index >= len {
            return Self::InvalidRaw(index);
        }
        match (
            registry.owner_active_record(),
            registry.owner_active_identity(),
        ) {
            (Some((path, Some(host))), _) => Self::Text(path.to_owned(), HostIdentity::new(host)),
            (Some((path, None)), Some(identity)) => Self::Unloaded(path.to_owned(), identity),
            _ => Self::InvalidRaw(index),
        }
    }

    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::None, Self::None) => true,
            (Self::InvalidRaw(a), Self::InvalidRaw(b)) => a == b,
            (Self::Unloaded(a, x), Self::Unloaded(b, y)) => a == b && x == y,
            (Self::Text(a, x), Self::Text(b, y)) => a == b && x.same(y),
            _ => false,
        }
    }
}

#[derive(Default)]
pub(crate) struct BindingClock {
    binding: ActiveBinding,
    epoch: u64,
    fault: Option<WorkspaceOwnerFault>,
}

impl BindingClock {
    pub(crate) fn seeded(registry: &TextDocumentRegistry) -> Self {
        Self {
            binding: ActiveBinding::capture(registry),
            ..Self::default()
        }
    }

    pub(crate) fn observe(&mut self, registry: &TextDocumentRegistry) {
        let binding = ActiveBinding::capture(registry);
        if !self.binding.same(&binding) {
            match self.epoch.checked_add(1) {
                Some(epoch) => self.epoch = epoch,
                None => self.fault = Some(WorkspaceOwnerFault::EpochOverflow),
            }
            self.binding = binding;
        }
    }

    pub(crate) fn epoch(&self) -> Result<u64, WorkspaceOwnerFault> {
        match self.fault {
            Some(fault) => Err(fault),
            None => Ok(self.epoch),
        }
    }
}

#[derive(Clone)]
pub struct WorkspaceBindingStamp {
    domain: Weak<()>,
    epoch: u64,
    binding: ActiveBinding,
}

impl WorkspaceBindingStamp {
    pub(crate) fn same_navigation_binding(&self, other: &Self) -> bool {
        self.domain.ptr_eq(&other.domain)
            && self.epoch == other.epoch
            && self.binding.same(&other.binding)
    }
}

impl super::WorkspaceAppOwner {
    pub fn binding_stamp(&self) -> Result<WorkspaceBindingStamp, WorkspaceOwnerFault> {
        Ok(WorkspaceBindingStamp {
            domain: Rc::downgrade(&self.domain),
            epoch: self.coordinator.owner_binding.epoch()?,
            binding: ActiveBinding::capture(self.coordinator.registry_for_owner()),
        })
    }

    pub fn accepts_binding(
        &self,
        stamp: &WorkspaceBindingStamp,
    ) -> Result<bool, WorkspaceOwnerFault> {
        let current = self.binding_stamp()?;
        Ok(current.domain.ptr_eq(&stamp.domain)
            && current.epoch == stamp.epoch
            && matches!(&current.binding, ActiveBinding::Text(_, _))
            && current.binding.same(&stamp.binding))
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod owner_overflow;

#[cfg(test)]
#[path = "binding/queued_group_overflow_tests.rs"]
mod queued_group_overflow_tests;
