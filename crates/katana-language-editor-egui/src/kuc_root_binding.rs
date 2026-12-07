use crate::before_input::BeforeInputError;
use katana_ui_core::egui::text_command_surface::KucInteractionLocator;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfaceHostRootFrame, EguiTextCommandSurfaceHostRootRecord,
    EguiTextCommandSurfaceHostRootRecordDimensions,
    EguiTextCommandSurfaceRootEventForwardingReceipt, EguiTextCommandSurfaceRootFactory,
    KucRootEventBatchForwarder,
};

/// KLE binding that retains only the opaque KUC host root.
///
/// leaseを再利用する経路は、KUCへ渡した時点の所有権移動で拒否する。
///
/// ```compile_fail
/// use katana_language_editor_egui::KucRootBinding;
/// use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease;
/// fn reuse(lease: EguiTextCommandSurfaceHostProjectionLease) {
///     let _ = KucRootBinding::new(lease);
///     let _ = KucRootBinding::new(lease);
/// }
/// ```
///
/// ```compile_fail
/// use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease;
/// fn duplicate(lease: EguiTextCommandSurfaceHostProjectionLease) {
///     let _ = lease.clone();
/// }
/// ```
pub struct KucRootBinding {
    root: Box<EguiTextCommandSurfaceHostRoot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KucRootBindingReceipt {
    root_identity: String,
    presentation_revision: u64,
    state_revision: u64,
    dimensions: EguiTextCommandSurfaceHostRootRecordDimensions,
    paint_plan_hash: String,
    record_hash: String,
    accessibility_snapshot_hash: String,
    correlation_fingerprint: String,
    event_batch_fingerprint: String,
    event_cardinality: usize,
    consumed_once: bool,
    forwarding: EguiTextCommandSurfaceRootEventForwardingReceipt,
}

#[path = "kuc_root_binding_receipt.rs"]
mod receipt;

mod error;
pub use error::{KucRootBindingError, KucRootBindingFactoryError};

#[path = "kuc_root_binding/before_input.rs"]
mod before_input;
#[path = "kuc_root_binding/selection_dialog.rs"]
mod selection_dialog;
mod ui_selection;
mod unforwarded;
pub use unforwarded::{ForwardedObservedKucFrame, UnforwardedKucFrame};

/// KUC所有のframeを、一回転送済みのreceiptとともに保持する結果です。
pub type KucRootClosedFrameResult<ForwarderError> = Result<
    (EguiTextCommandSurfaceHostRootFrame, KucRootBindingReceipt),
    KucRootBindingError<ForwarderError>,
>;

#[cfg(feature = "storybook-artifacts")]
#[path = "kuc_root_binding/artifact.rs"]
mod artifact;

impl KucRootBinding {
    pub fn new(
        initial_lease: EguiTextCommandSurfaceHostProjectionLease,
    ) -> Result<Self, KucRootBindingFactoryError> {
        /* WHY: 大きな保持ルートを、この境界から先の値移動でスタックに重ねない。 */
        let root =
            Box::new(EguiTextCommandSurfaceRootFactory::new().retain_with_lease(initial_lease)?);
        Ok(Self { root })
    }

    pub fn show_and_forward_once<Forwarder>(
        &mut self,
        lease: EguiTextCommandSurfaceHostProjectionLease,
        ui: &mut egui::Ui,
        forwarder: &mut Forwarder,
    ) -> Result<KucRootBindingReceipt, KucRootBindingError<Forwarder::Error>>
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        self.show_synchronized_frame(lease, ui, forwarder)
            .map(|(_, receipt)| receipt)
    }

    /// 最終passの採取まで保持できる、KUC所有のframeと転送済みreceiptを返します。
    /// 描画passごとに呼び、Context全体の最終passの選択は呼出し側で行います。
    pub fn show_with_closed_frame<Forwarder>(
        &mut self,
        lease: EguiTextCommandSurfaceHostProjectionLease,
        ui: &mut egui::Ui,
        forwarder: &mut Forwarder,
    ) -> KucRootClosedFrameResult<Forwarder::Error>
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        self.show_synchronized_frame(lease, ui, forwarder)
    }

    pub fn show_current_and_forward_once<Forwarder>(
        &mut self,
        ui: &mut egui::Ui,
        forwarder: &mut Forwarder,
    ) -> Result<KucRootBindingReceipt, KucRootBindingError<Forwarder::Error>>
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        self.show_frame(ui, forwarder).map(|(_, receipt)| receipt)
    }

    pub fn show_with_opaque_frame<Forwarder, Callback>(
        &mut self,
        lease: EguiTextCommandSurfaceHostProjectionLease,
        ui: &mut egui::Ui,
        forwarder: &mut Forwarder,
        callback: Callback,
    ) -> Result<KucRootBindingReceipt, KucRootBindingError<Forwarder::Error>>
    where
        Forwarder: KucRootEventBatchForwarder,
        Callback: FnOnce(&KucInteractionLocator),
    {
        let (frame, receipt) = self.show_with_closed_frame(lease, ui, forwarder)?;
        callback(frame.interaction_locator());
        Ok(receipt)
    }

    fn show_synchronized_frame<Forwarder>(
        &mut self,
        lease: EguiTextCommandSurfaceHostProjectionLease,
        ui: &mut egui::Ui,
        forwarder: &mut Forwarder,
    ) -> KucRootClosedFrameResult<Forwarder::Error>
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        self.show_synchronized_frame_observed(lease, ui, forwarder, |_| {
            Ok::<_, std::convert::Infallible>(())
        })
        .map_err(BeforeInputError::into_frame)
    }

    fn show_frame<Forwarder>(
        &mut self,
        ui: &mut egui::Ui,
        forwarder: &mut Forwarder,
    ) -> KucRootClosedFrameResult<Forwarder::Error>
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        let frame = self.root.show(ui).map_err(KucRootBindingError::Render)?;
        let forwarding = frame
            .forward_events_once(forwarder)
            .map_err(KucRootBindingError::Forward)?;
        let receipt = binding_receipt(frame.record(), forwarding);
        Ok((frame, receipt))
    }
}

fn binding_receipt(
    record: &EguiTextCommandSurfaceHostRootRecord,
    forwarding: EguiTextCommandSurfaceRootEventForwardingReceipt,
) -> KucRootBindingReceipt {
    let correlation_fingerprint = forwarding.correlation_fingerprint().to_owned();
    let event_batch_fingerprint = forwarding.event_batch_fingerprint().to_owned();
    let event_cardinality = forwarding.event_cardinality();
    let consumed_once = forwarding.consumed_once();

    KucRootBindingReceipt {
        root_identity: record.identity().to_owned(),
        presentation_revision: record.presentation_revision(),
        state_revision: record.state_revision(),
        dimensions: record.dimensions(),
        paint_plan_hash: record.paint_plan_hash().to_owned(),
        record_hash: record.record_hash().to_owned(),
        accessibility_snapshot_hash: record.accessibility_snapshot_hash().to_owned(),
        correlation_fingerprint,
        event_batch_fingerprint,
        event_cardinality,
        consumed_once,
        forwarding,
    }
}

#[path = "kuc_root_binding_source_tests.rs"]
mod source_contract;
