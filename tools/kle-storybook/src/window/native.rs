use super::{
    StorybookWindowApp,
    exit::{NativeHostCreationError, WindowLifecycleFailure, record_first},
};
use crate::host_types::StorybookHost;
use std::{
    error::Error,
    path::Path,
    sync::{Arc, Mutex},
};

pub(super) fn create(
    slot: Arc<Mutex<Option<WindowLifecycleFailure>>>,
    frame_limit: Option<usize>,
    workspace: &Path,
) -> Result<Box<dyn eframe::App>, Box<dyn Error + Send + Sync>> {
    let coordinator = super::coordinator::NativeCoordinator::default();
    #[cfg(feature = "native-acceptance")]
    let coordinator = coordinator.with_observation(workspace, frame_limit)?;
    let host = StorybookHost::functional_workspace(workspace).map_err(|error| {
        record_first(&slot, WindowLifecycleFailure::Host(error.clone()));
        Box::new(NativeHostCreationError(error)) as Box<dyn Error + Send + Sync>
    })?;
    Ok(Box::new(StorybookWindowApp {
        host,
        frame_limit,
        frames_rendered: 0,
        lifecycle_error: slot,
        coordinator,
    }))
}
