use super::{KucRootBinding, KucRootBindingError, KucRootClosedFrameResult, binding_receipt};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRootFrame,
    KucRootEventBatchForwarder, KucUiSelectionObservation,
};
use std::convert::Infallible;

/// 未配送のKUC frameです。Context終了の証明ではありません。
/// 呼出し側はContext全体が戻ってから配送してください。
///
/// ```compile_fail
/// use katana_language_editor_egui::UnforwardedKucFrame;
/// fn duplicate(frame: UnforwardedKucFrame) { let _ = frame.clone(); }
/// ```
///
/// ```compile_fail
/// use katana_language_editor_egui::UnforwardedKucFrame;
/// let _ = UnforwardedKucFrame {};
/// ```
///
/// ```compile_fail
/// use katana_language_editor_egui::{KucRootBinding, UnforwardedKucFrame};
/// use katana_ui_core::egui::text_command_surface::KucRootEventBatchForwarder;
/// fn twice<F: KucRootEventBatchForwarder>(root: &mut KucRootBinding, frame: UnforwardedKucFrame, forwarder: &mut F) {
///     let _ = root.forward_unforwarded(frame, forwarder);
///     let _ = root.forward_unforwarded(frame, forwarder);
/// }
/// ```
pub struct UnforwardedKucFrame {
    retained: RetainedFrame,
}

struct RetainedFrame {
    frame: EguiTextCommandSurfaceHostRootFrame,
    before_input: KucUiSelectionObservation,
}

/// KUCによる一回限りの配送が成功したフレームと、その入力前観測です。
///
/// ```compile_fail
/// use katana_language_editor_egui::ForwardedObservedKucFrame;
/// let _ = ForwardedObservedKucFrame {};
/// ```
///
/// ```compile_fail
/// use katana_language_editor_egui::ForwardedObservedKucFrame;
/// fn twice(frame: ForwardedObservedKucFrame) {
///     let _ = frame.into_parts();
///     let _ = frame.into_parts();
/// }
/// ```
pub struct ForwardedObservedKucFrame {
    retained: RetainedFrame,
    receipt: super::KucRootBindingReceipt,
}

impl ForwardedObservedKucFrame {
    pub(crate) fn before(&self) -> &KucUiSelectionObservation {
        &self.retained.before_input
    }

    pub(crate) fn after(&self) -> &KucUiSelectionObservation {
        self.retained.frame.ui_selection_after_input()
    }

    pub(crate) fn receipt(&self) -> &super::KucRootBindingReceipt {
        &self.receipt
    }

    pub fn into_parts(
        self,
    ) -> (
        KucUiSelectionObservation,
        EguiTextCommandSurfaceHostRootFrame,
        super::KucRootBindingReceipt,
    ) {
        (
            self.retained.before_input,
            self.retained.frame,
            self.receipt,
        )
    }
}

impl UnforwardedKucFrame {
    #[cfg(feature = "storybook-artifacts")]
    pub fn write_artifact(
        &self,
        dir: &std::path::Path,
        stage: &str,
    ) -> Result<
        katana_ui_core::egui::OpaqueRootArtifactReceipt,
        katana_ui_core::egui::OpaqueRootArtifactReceiptError,
    > {
        katana_ui_core::egui::OpaqueRootArtifactReceiptWriter::new().write(
            &self.retained.frame,
            dir,
            stage,
        )
    }

    /// KUCが入力処理前に取得したopaque観測です。解釈や加工は行いません。
    pub fn before_input_observation(&self) -> &KucUiSelectionObservation {
        &self.retained.before_input
    }

    pub fn after_input_observation(&self) -> &KucUiSelectionObservation {
        self.retained.frame.ui_selection_after_input()
    }
}

impl KucRootBinding {
    pub fn synchronize_projection(
        &mut self,
        lease: EguiTextCommandSurfaceHostProjectionLease,
    ) -> Result<bool, KucRootBindingError<Infallible>> {
        self.root
            .synchronize_with_lease(lease)
            .map_err(KucRootBindingError::Synchronize)
    }

    /// providerを再同期せず描画します。配送はContext終了後に行ってください。
    pub fn show_current_unforwarded(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Result<UnforwardedKucFrame, KucRootBindingError<Infallible>> {
        let before_input = self.root.ui_selection_before_input();
        self.root
            .show(ui)
            .map(|frame| UnforwardedKucFrame {
                retained: RetainedFrame {
                    frame,
                    before_input,
                },
            })
            .map_err(KucRootBindingError::Render)
    }

    pub fn forward_unforwarded<Forwarder: KucRootEventBatchForwarder>(
        &mut self,
        pending: UnforwardedKucFrame,
        forwarder: &mut Forwarder,
    ) -> KucRootClosedFrameResult<Forwarder::Error> {
        self.forward_observed_unforwarded(pending, forwarder)
            .map(|observed| {
                let (_, frame, receipt) = observed.into_parts();
                (frame, receipt)
            })
    }

    pub fn forward_observed_unforwarded<Forwarder: KucRootEventBatchForwarder>(
        &mut self,
        pending: UnforwardedKucFrame,
        forwarder: &mut Forwarder,
    ) -> Result<ForwardedObservedKucFrame, KucRootBindingError<Forwarder::Error>> {
        let retained = pending.retained;
        let forwarding = self
            .root
            .forward_global_events_once(&retained.frame, forwarder)
            .map_err(KucRootBindingError::Forward)?;
        let receipt = binding_receipt(retained.frame.record(), forwarding);
        Ok(ForwardedObservedKucFrame { retained, receipt })
    }
}
