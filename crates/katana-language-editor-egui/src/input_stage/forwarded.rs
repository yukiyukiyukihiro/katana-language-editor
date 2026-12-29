use super::{Editor, ForwardedObservedKucFrame, InputStageProvider, Lease};
use crate::{KucRootBindingReceipt, RestoredUiSelection};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceRootFactoryError, KucUiSelectionObservation, KucUiSelectionRestoreError,
    KucUiSelectionRestoreRequest,
};
use std::rc::Rc;

type Request = Rc<KucUiSelectionRestoreRequest>;

pub struct ForwardedInput<'r, P> {
    editor: &'r mut Editor<P>,
    observed: ForwardedObservedKucFrame,
    time: f64,
    first_before: Option<KucUiSelectionObservation>,
}

pub struct RestoredInputBefore<'s> {
    _receipt: RestoredUiSelection<'s>,
}

#[derive(Debug)]
pub enum StageRestoreError {
    Synchronize(EguiTextCommandSurfaceRootFactoryError),
    Restore(KucUiSelectionRestoreError),
    MissingBefore,
    ReceiptMismatch,
}

impl<'r, P: InputStageProvider> ForwardedInput<'r, P> {
    pub(super) fn new(
        editor: &'r mut Editor<P>,
        observed: ForwardedObservedKucFrame,
        time: f64,
        first_before: Option<KucUiSelectionObservation>,
    ) -> Self {
        Self {
            editor,
            observed,
            time,
            first_before,
        }
    }

    pub fn time(&self) -> f64 {
        self.time
    }
    /// 複数passを通じた入力直前の観測。最終passの生の観測はfinishで返す。
    pub fn before(&self) -> &KucUiSelectionObservation {
        self.first_before
            .as_ref()
            .unwrap_or_else(|| self.observed.before())
    }
    pub fn after(&self) -> &KucUiSelectionObservation {
        self.observed.after()
    }
    pub fn receipt(&self) -> &KucRootBindingReceipt {
        self.observed.receipt()
    }

    pub fn restore_candidate(
        &mut self,
        lease: Lease,
        request: Request,
    ) -> Result<RestoredUiSelection<'_>, StageRestoreError> {
        self.editor
            .prepare_ui_selection_restore_with_lease(lease)
            .map_err(StageRestoreError::Synchronize)?
            .restore_owned_once(request)
            .map_err(StageRestoreError::Restore)
    }

    pub fn restore_before(
        &mut self,
        lease: Lease,
    ) -> Result<RestoredInputBefore<'_>, StageRestoreError> {
        let snapshot = self
            .before()
            .snapshot()
            .ok_or(StageRestoreError::MissingBefore)?;
        let request = Rc::new(snapshot.restore_request());
        let receipt = self.restore_candidate(lease, Rc::clone(&request))?;
        if !receipt.matches_request(&request) {
            return Err(StageRestoreError::ReceiptMismatch);
        }
        Ok(RestoredInputBefore { _receipt: receipt })
    }

    pub fn finish(self) -> ForwardedObservedKucFrame {
        self.observed
    }
}
