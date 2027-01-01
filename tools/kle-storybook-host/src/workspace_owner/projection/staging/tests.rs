mod assertions;
mod delivery_attempts;
mod fixture;
mod queue_lifecycle;
mod rejection_lifecycle;

use super::super::{
    WorkspaceEffectOutcome, WorkspaceLeaseProvider, WorkspaceProjectionError, WorkspaceRejection,
};
use crate::event_batch::EventBatch;
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::{
    egui::text_command_surface::KucOpaqueHostEffectBatch, text_surface::TextSurfaceEvent,
};
use std::{cell::RefCell, error::Error, rc::Rc};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

fn effect(
    provider: &mut WorkspaceLeaseProvider,
) -> Result<KucOpaqueHostEffectBatch, Box<dyn Error>> {
    let _lease = provider.retain_lease().map_err(|e| format!("{e:?}"))?;
    let owner = provider.owner.try_borrow()?;
    let stamp = owner.binding_stamp()?;
    let host = owner.coordinator.active_host().ok_or("missing host")?;
    let scope = provider
        .effect_scope(&owner, &stamp, owner.projection.revision)
        .with_staging(provider.staging.capture()?);
    Ok(scope.effect(
        host.state().revision,
        EventBatch {
            text: vec![TextSurfaceEvent::SelectionChanged {
                selection_start: 3,
                selection_end: 2,
            }],
            toolbar: Vec::new(),
            search: Vec::new(),
        },
    ))
}

fn provider(owner: super::super::WorkspaceAppOwner) -> WorkspaceLeaseProvider {
    WorkspaceLeaseProvider::new(Rc::new(RefCell::new(owner)))
}
