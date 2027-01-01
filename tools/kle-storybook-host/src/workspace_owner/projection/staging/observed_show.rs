use super::{PendingInput, StagedDocumentFrame};
use crate::{
    HistoryBinding, ObservedShowError, ObservedShowObserverError, ObservedStagedDocumentFrame,
};
use katana_language_editor_egui::{EguiTextCommandSurfaceEditor, UnforwardedKucFrame};
use katana_language_editor_egui::{EguiTextCommandSurfaceEditorError, PreparedEditorFrame};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, KucRootEventBatchForwarder, KucUiSelectionObservation,
};

type ForwardError<E> = EguiTextCommandSurfaceEditorError<super::super::WorkspaceProjectionError, E>;

#[derive(Debug, thiserror::Error)]
pub enum StagedForwardError<ForwarderError> {
    #[error("sealed stage forwarding failed: {0:?}")]
    Stage(katana_language_editor_egui::StageForwardError<ForwarderError>),
    #[error("staged frame does not belong to the editor provider")]
    WrongProvider,
    #[error("no active history binding is available")]
    MissingBinding,
    #[error(transparent)]
    Projection(#[from] super::super::WorkspaceProjectionError),
    #[error(transparent)]
    Forward(#[from] ForwardError<ForwarderError>),
    #[error(transparent)]
    Complete(#[from] crate::CompleteRuntimeError),
}

type ShowError<E> =
    ObservedShowError<EguiTextCommandSurfaceEditorError<super::super::WorkspaceProjectionError, E>>;
type Draw = (
    KucUiSelectionObservation,
    EguiTextCommandSurfaceHostRootFrame,
    katana_language_editor_egui::KucRootBindingReceipt,
);

impl StagedDocumentFrame {
    pub(crate) fn isolated_history_operation(
        &self,
    ) -> Option<katana_ui_core::text_surface::TextSurfaceHistoryOperation> {
        if !self.queue.open.get() || self.queue.taken.get() {
            return None;
        }
        let pending = self.queue.pending.take();
        let operation = match pending.as_slice() {
            [effect] => match effect.input.as_ref() {
                Some(PendingInput::Document(batch)) => batch.isolated_history_operation(),
                _ => None,
            },
            _ => None,
        };
        self.queue.pending.set(pending);
        operation
    }

    pub fn forward_observed<Forwarder>(
        self,
        editor: &mut EguiTextCommandSurfaceEditor<super::super::WorkspaceLeaseProvider>,
        pending: UnforwardedKucFrame,
        forwarder: &mut Forwarder,
        time: f64,
    ) -> Result<ObservedStagedDocumentFrame, StagedForwardError<Forwarder::Error>>
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        let provider = editor.projection_provider();
        if !provider.staging.matches_captured(&self.queue)? {
            return Err(StagedForwardError::WrongProvider);
        }
        let binding = provider
            .active_history_binding()?
            .ok_or(StagedForwardError::MissingBinding)?;
        let forwarded = editor.forward_observed_unforwarded(pending, forwarder)?;
        let (before, closed_kuc_opaque_frame, receipt) = forwarded.into_parts();
        Ok(ObservedStagedDocumentFrame {
            staging: self,
            before,
            closed_kuc_opaque_frame,
            receipt,
            time,
            binding,
        })
    }

    pub fn show_observed<Forwarder>(
        self,
        time: f64,
        binding: HistoryBinding,
        draw: PreparedEditorFrame<'_, super::super::WorkspaceLeaseProvider, Forwarder>,
    ) -> Result<ObservedStagedDocumentFrame, ShowError<Forwarder::Error>>
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        self.check_observed_ready()?;
        let (before, closed_kuc_opaque_frame, receipt) = self.invoke_observed_port(draw)?;
        Ok(ObservedStagedDocumentFrame {
            staging: self,
            before,
            closed_kuc_opaque_frame,
            receipt,
            time,
            binding,
        })
    }

    fn invoke_observed_port<Forwarder>(
        &self,
        draw: PreparedEditorFrame<'_, super::super::WorkspaceLeaseProvider, Forwarder>,
    ) -> Result<Draw, ShowError<Forwarder::Error>>
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        self.queue.captured.set(false);
        let mut before = None;
        let (opaque_kuc_frame, receipt) = draw
            .show_with_before_input_observer(|value| {
                if !self.queue.captured.get() {
                    return Err(ObservedShowObserverError::WrongProvider);
                }
                before = Some(value);
                Ok(())
            })
            .map_err(ObservedShowError::Port)?;
        Ok((
            before.ok_or(ObservedShowError::MissingBefore)?,
            opaque_kuc_frame,
            receipt,
        ))
    }

    fn check_observed_ready<FrameError>(&self) -> Result<(), ObservedShowError<FrameError>> {
        if !self.queue.open.get() || self.queue.taken.get() {
            return Err(ObservedShowError::Closed);
        }
        let pending = self.queue.pending.take();
        let empty = pending.is_empty();
        self.queue.pending.set(pending);
        if !empty {
            return Err(ObservedShowError::NotEmpty);
        }
        Ok(())
    }
}
