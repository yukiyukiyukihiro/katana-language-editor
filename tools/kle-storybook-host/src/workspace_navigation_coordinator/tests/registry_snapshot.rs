use super::{outer_state::OuterState, support::TestResult};
use crate::{
    Activation, DocumentState, FunctionalEditorHost, WorkspaceNavigationCoordinator as Coordinator,
};
use std::{
    path::{Path, PathBuf},
    rc::Rc,
};

pub(super) struct RegistrySnapshot {
    paths: Vec<PathBuf>,
    active_path: Option<PathBuf>,
    active_host: Option<FunctionalEditorHost>,
    hosts: Vec<(FunctionalEditorHost, DocumentState)>,
}

impl RegistrySnapshot {
    pub(super) fn capture(coordinator: &Coordinator, hosts: &[FunctionalEditorHost]) -> Self {
        assert_eq!(coordinator.open_count(), hosts.len());
        Self {
            paths: coordinator.paths().map(Path::to_path_buf).collect(),
            active_path: coordinator.active_path().map(Path::to_path_buf),
            active_host: coordinator.active_host().cloned(),
            hosts: hosts
                .iter()
                .map(|host| (host.clone(), host.state()))
                .collect(),
        }
    }

    pub(super) fn assert_unchanged(&self, coordinator: &mut Coordinator) -> TestResult {
        let outer = OuterState::capture(coordinator);
        assert_eq!(coordinator.open_count(), self.paths.len());
        assert_eq!(
            coordinator
                .paths()
                .map(Path::to_path_buf)
                .collect::<Vec<_>>(),
            self.paths
        );
        self.assert_active(coordinator);
        self.assert_registered_hosts(coordinator)?;
        self.assert_active(coordinator);
        outer.assert_unchanged(coordinator);
        Ok(())
    }

    fn assert_active(&self, coordinator: &Coordinator) {
        assert_eq!(coordinator.active_path(), self.active_path.as_deref());
        assert_eq!(
            self.active_host.is_some(),
            coordinator.active_host().is_some()
        );
        if let (Some(before), Some(after)) = (&self.active_host, coordinator.active_host()) {
            assert!(Rc::ptr_eq(&before.shared(), &after.shared()));
        }
    }

    fn assert_registered_hosts(&self, coordinator: &mut Coordinator) -> TestResult {
        for (path, (host, state)) in self.paths.iter().zip(&self.hosts) {
            assert_eq!(host.state(), *state);
            assert_eq!(
                coordinator.registry.activate_text(path, false)?,
                Activation::Reused
            );
            let active = coordinator.active_host().ok_or("active host")?;
            assert!(Rc::ptr_eq(&host.shared(), &active.shared()));
            assert_eq!(active.state(), *state);
        }
        if let Some(path) = &self.active_path {
            assert_eq!(
                coordinator.registry.activate_text(path, false)?,
                Activation::Reused
            );
        } else {
            assert!(self.paths.is_empty());
        }
        Ok(())
    }
}
