use crate::{HistoryBinding, HistoryObservation, StagedDocumentFrame};
use katana_language_editor_egui::{BeforeInputError, KucRootBindingReceipt};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, KucUiSelectionObservation,
};

#[path = "observed_frame/complete_runtime.rs"]
mod complete_runtime;
#[path = "observed_frame/restore.rs"]
mod restore;
pub use complete_runtime::CompleteRuntimeError;

/// 実描画と同じ staging queue を一回だけ消費する所有者です。
///
/// ```compile_fail
/// use kle_storybook_host::ObservedStagedDocumentFrame;
/// let _ = ObservedStagedDocumentFrame::new();
/// ```
/// ```compile_fail
/// use kle_storybook_host::HistoryObservation;
/// ```
/// ```compile_fail
/// use kle_storybook_host::PendingDocumentEffect;
/// let _ = PendingDocumentEffect::consume_observed;
/// ```
/// ```compile_fail
/// use kle_storybook_host::ObservedStagedDocumentFrame;
/// fn consume_twice(frame: ObservedStagedDocumentFrame) {
///     let _ = frame.consume();
///     let _ = frame.consume();
/// }
/// ```
pub struct ObservedStagedDocumentFrame {
    pub(crate) staging: StagedDocumentFrame,
    pub(crate) before: KucUiSelectionObservation,
    pub(crate) closed_kuc_opaque_frame: EguiTextCommandSurfaceHostRootFrame,
    pub(crate) receipt: KucRootBindingReceipt,
    pub(crate) time: f64,
    pub(crate) binding: HistoryBinding,
}

#[derive(Debug)]
pub enum ObservedShowObserverError {
    WrongProvider,
}

#[derive(Debug)]
pub enum ObservedShowError<FrameError> {
    Closed,
    NotEmpty,
    MissingBefore,
    Port(BeforeInputError<FrameError, ObservedShowObserverError>),
}

#[derive(Debug, thiserror::Error)]
pub enum ObservedFrameError {
    #[error("history frame observation is invalid or unavailable")]
    InvalidObservation,
    #[error("staged frame is closed")]
    Closed,
    #[error("no staged document effect")]
    NoEffect,
    #[error("multiple staged document effects")]
    MultipleEffects,
    #[error(transparent)]
    Effect(#[from] crate::ObservedDocumentEffectError),
}

#[derive(Debug, thiserror::Error)]
pub enum ObservedIsolatedHistoryError {
    #[error("staged event is not an isolated undo or redo")]
    NotIsolatedHistory,
    #[error("history observation is invalid or unavailable")]
    InvalidObservation,
    #[error("staged frame is closed")]
    Closed,
    #[error("staged frame contains multiple effects")]
    MultipleEffects,
    #[error("staged frame mixes history with another effect")]
    MixedEffect,
    #[error("history effect was rejected: {0:?}")]
    Rejected(crate::WorkspaceRejection),
    #[error("history operation was rejected: {0}")]
    OperationRejected(String),
    #[error("history restore failed: {0}")]
    Fault(String),
    #[error(transparent)]
    Projection(#[from] crate::WorkspaceProjectionError),
}

impl ObservedStagedDocumentFrame {
    pub fn isolated_history_operation(
        &self,
    ) -> Option<katana_ui_core::text_surface::TextSurfaceHistoryOperation> {
        if !self.receipt.consumed_once() {
            return None;
        }
        self.staging.isolated_history_operation()
    }

    pub fn kuc_opaque_frame(&self) -> &EguiTextCommandSurfaceHostRootFrame {
        &self.closed_kuc_opaque_frame
    }

    pub fn receipt(&self) -> &KucRootBindingReceipt {
        &self.receipt
    }

    pub fn consume(self) -> Result<(), ObservedFrameError> {
        let observation = HistoryObservation::new(
            self.time,
            self.binding,
            self.before,
            self.closed_kuc_opaque_frame
                .ui_selection_after_input()
                .clone(),
        );
        if !self.receipt.consumed_once() || observation.snapshots().is_err() {
            return Err(ObservedFrameError::InvalidObservation);
        }
        let mut effects = self
            .staging
            .take()
            .map_err(|_| ObservedFrameError::Closed)?;
        match effects.len() {
            0 => Err(ObservedFrameError::NoEffect),
            1 => effects
                .remove(0)
                .consume_observed(observation)
                .map_err(|error| match error {
                    crate::ObservedDocumentEffectError::InvalidObservation => {
                        ObservedFrameError::InvalidObservation
                    }
                    other => ObservedFrameError::Effect(other),
                }),
            _ => Err(ObservedFrameError::MultipleEffects),
        }
    }
}
