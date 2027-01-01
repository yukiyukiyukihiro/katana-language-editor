use super::{WorkspaceEffectOutcome, WorkspaceEffectScope, WorkspaceProjectionError};
use crate::{
    WorkspaceGlobalOperation, WorkspaceLeaseProvider, global_operation::GlobalOperationRequest,
};
use katana_ui_core::egui::text_command_surface::{
    KucOpaqueHostEffectBatch, KucOpaqueHostEffectError,
};

mod apply;
mod capture;

impl WorkspaceLeaseProvider {
    /// 現在のloaded文書へ型付き操作を準備する。KUC入力の認可証明ではない。
    /// captureではIOやwakeupを発生させず、消費時に同じ投影を再検証する。
    pub fn prepare_global_operation(
        &self,
        operation: WorkspaceGlobalOperation,
    ) -> Result<Option<KucOpaqueHostEffectBatch>, WorkspaceProjectionError> {
        let owner = self
            .owner
            .try_borrow()
            .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
        capture::CapturedOperation::capture(self, &owner, operation)
            .map(|capture| capture.map(capture::CapturedOperation::into_effect))
    }
}

impl WorkspaceEffectScope {
    fn consume_global(
        &self,
        revision: u64,
        request: GlobalOperationRequest,
    ) -> Result<(), KucOpaqueHostEffectError> {
        let outcome = self.apply_global(revision, request);
        if request.operation == WorkspaceGlobalOperation::Save
            && matches!(&outcome, WorkspaceEffectOutcome::OperationRejected(_))
        {
            self.protect_global_notice();
        }
        let fault = matches!(&outcome, WorkspaceEffectOutcome::Fault(_));
        self.result.record(outcome);
        if fault {
            Err(KucOpaqueHostEffectError)
        } else {
            Ok(())
        }
    }
}
