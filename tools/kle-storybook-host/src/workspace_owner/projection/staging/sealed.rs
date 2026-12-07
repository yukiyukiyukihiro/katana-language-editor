use super::{PendingDocumentEffect, SealedPhase, StagedDocumentFrame, StagedForwardError};
use crate::{WorkspaceDialogLabels, WorkspaceLeaseProvider, WorkspaceProjectionError};
use katana_language_editor_egui::{
    BoundStageInput, ForwardedInput, ForwardedObservedKucFrame, InputStageKey, InputStageProvider,
    StageAttachments, StageAuthority, StageProjection,
};
use katana_ui_core::egui::text_command_surface::{KucGlobalShortcut, KucRootEventBatchForwarder};
use std::rc::Rc;
mod completion;
mod global_search;
mod restore;
mod source;
use global_search::GlobalSearch;
use source::Source;

pub struct WorkspaceGrant(StageAttachments);

impl InputStageProvider for WorkspaceLeaseProvider {
    type Grant = WorkspaceGrant;
    fn open_grant(grant: Self::Grant) -> StageAttachments {
        grant.0
    }
}

pub struct WorkspaceInputScope {
    source: Source,
    staging: StagedDocumentFrame,
    authority: StageAuthority<WorkspaceLeaseProvider>,
    global_search: GlobalSearch,
}

pub struct BoundObservedRuntime<'r> {
    source: Source,
    effect: Option<PendingDocumentEffect>,
    port: ForwardedInput<'r, WorkspaceLeaseProvider>,
    _staging: StagedDocumentFrame,
    global_search: GlobalSearch,
}

impl WorkspaceLeaseProvider {
    pub fn begin_workspace_input(
        &self,
        key: InputStageKey<Self>,
        labels: &WorkspaceDialogLabels,
    ) -> Result<(WorkspaceInputScope, StageProjection<Self>), WorkspaceProjectionError> {
        self.begin_workspace_input_with_search_shortcut(key, labels, None)
    }

    pub fn begin_workspace_input_with_search_shortcut(
        &self,
        key: InputStageKey<Self>,
        labels: &WorkspaceDialogLabels,
        shortcut: Option<KucGlobalShortcut>,
    ) -> Result<(WorkspaceInputScope, StageProjection<Self>), WorkspaceProjectionError> {
        let provider = key.provider().clone();
        if !Rc::ptr_eq(&self.owner, &provider.owner)
            || !self.staging.same_registration(&provider.staging)
        {
            return Err(WorkspaceProjectionError::WrongProvider);
        }
        let staging = provider.staging.begin_sealed()?;
        let dialog = provider.project_search_dialog(labels)?;
        let lease = provider.issue_with_queue(None, Some(Rc::downgrade(&staging.queue)))?;
        let (lease, global_search) = GlobalSearch::prepare(&provider, lease, shortcut)?;
        let source = Source::capture(provider)?;
        let (projection, authority) = key.seal(WorkspaceGrant((dialog, lease)));
        Ok((
            WorkspaceInputScope {
                source,
                staging,
                authority,
                global_search,
            },
            projection,
        ))
    }
}

impl WorkspaceInputScope {
    pub fn forward<'r, F: KucRootEventBatchForwarder>(
        self,
        input: BoundStageInput<'r, '_, WorkspaceLeaseProvider, F>,
    ) -> Result<BoundObservedRuntime<'r>, StagedForwardError<F::Error>> {
        self.forward_runtime(input)
    }

    pub fn forward_runtime<'r, F: KucRootEventBatchForwarder>(
        self,
        input: BoundStageInput<'r, '_, WorkspaceLeaseProvider, F>,
    ) -> Result<BoundObservedRuntime<'r>, StagedForwardError<F::Error>> {
        if !self.authority.matches(&input) {
            return Err(StagedForwardError::WrongProvider);
        }
        self.source.validate()?;
        let phase = arm(&self.staging)?;
        let port = self
            .authority
            .forward(input)
            .map_err(StagedForwardError::Stage)?;
        let effect = claim(&self.staging, phase.replace(SealedPhase::Poisoned))?;
        Ok(BoundObservedRuntime {
            source: self.source,
            effect,
            port,
            _staging: self.staging,
            global_search: self.global_search,
        })
    }

    pub fn forward_complete_runtime<'r, F: KucRootEventBatchForwarder>(
        self,
        input: BoundStageInput<'r, '_, WorkspaceLeaseProvider, F>,
    ) -> Result<ForwardedObservedKucFrame, StagedForwardError<F::Error>> {
        Ok(self.forward(input)?.complete()?)
    }
}

fn arm(
    staging: &StagedDocumentFrame,
) -> Result<&std::cell::Cell<SealedPhase>, WorkspaceProjectionError> {
    let queue = &staging.queue;
    let phase = queue
        .sealed
        .as_ref()
        .ok_or(WorkspaceProjectionError::StagedFrameClosed)?;
    let pending = queue.pending.take();
    let empty = pending.is_empty();
    queue.pending.set(pending);
    if !queue.open.get()
        || queue.taken.get()
        || !empty
        || phase.replace(SealedPhase::Poisoned) != SealedPhase::Open
    {
        return Err(WorkspaceProjectionError::StagedFrameClosed);
    }
    phase.set(SealedPhase::Armed);
    Ok(phase)
}

fn claim(
    staging: &StagedDocumentFrame,
    disposition: SealedPhase,
) -> Result<Option<PendingDocumentEffect>, WorkspaceProjectionError> {
    let mut effects = staging.take()?;
    staging.queue.open.set(false);
    match disposition {
        SealedPhase::DeliveredIdle if effects.is_empty() => Ok(None),
        SealedPhase::DeliveredEffect if effects.len() == 1 => Ok(effects.pop()),
        _ => Err(WorkspaceProjectionError::StagedFrameClosed),
    }
}
