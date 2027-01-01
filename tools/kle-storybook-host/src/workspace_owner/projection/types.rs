use super::super::WorkspaceOwnerFault;
use crate::HostError;
use std::{cell::Cell, collections::VecDeque, rc::Rc};

/// IO拒否が後続frameの成功で消えないよう、実適用結果をFIFOで保持する。
///
/// 配送個体の一回消費はKUCのmove契約で保証し、lease全体を消費済みにしない。
/// ```compile_fail
/// use katana_ui_core::egui::text_command_surface::KucOpaqueHostEffectBatch;
/// fn twice(effect: KucOpaqueHostEffectBatch) {
///     let _ = effect.consume_once();
///     let _ = effect.consume_once();
/// }
/// ```
/// ```compile_fail
/// use katana_ui_core::egui::text_command_surface::{
///     EguiTextCommandSurfaceRootEventTransport, KucRootEventBatchDispatcher,
/// };
/// fn twice<D: KucRootEventBatchDispatcher>(
///     transport: EguiTextCommandSurfaceRootEventTransport, dispatcher: &mut D,
/// ) {
///     let _ = transport.dispatch_once(dispatcher);
///     let _ = transport.dispatch_once(dispatcher);
/// }
/// ```
#[derive(Clone, Default)]
pub struct WorkspaceEffectLog(Rc<Cell<VecDeque<WorkspaceEffectOutcome>>>);

impl WorkspaceEffectLog {
    pub fn take(&self) -> Option<WorkspaceEffectOutcome> {
        let mut outcomes = self.0.take();
        let first = outcomes.pop_front();
        self.0.set(outcomes);
        first
    }

    pub fn drain(&self) -> Vec<WorkspaceEffectOutcome> {
        self.0.take().into_iter().collect()
    }

    pub(super) fn record(&self, outcome: WorkspaceEffectOutcome) {
        let mut outcomes = self.0.take();
        outcomes.push_back(outcome);
        self.0.set(outcomes);
    }
}

#[derive(Debug, thiserror::Error)]
pub enum WorkspaceProjectionError {
    #[error("stage key belongs to a different workspace provider")]
    WrongProvider,
    #[error("staged document frame is already open")]
    StagedFrameAlreadyOpen,
    #[error("staged document frame registration is borrowed")]
    StagedFrameBorrow,
    #[error("staged document frame is closed")]
    StagedFrameClosed,
    #[error("retained tab dispatch is already active")]
    TabDispatchReentry,
    #[error("retained tab relay is borrowed")]
    TabRelayBorrow,
    #[error("retained tab relay contains an undelivered proposal")]
    TabRelayOccupied,
    #[error("retained tab relay did not deliver the accepted proposal")]
    MissingTabRelayProposal,
    #[error("retained tab delivery port is borrowed")]
    TabPortBorrow,
    #[error("retained tab delivery port is missing")]
    MissingTabPort,
    #[error("workspace owner is borrowed")]
    OwnerBorrow,
    #[error("workspace host is borrowed")]
    HostBorrow,
    #[error("workspace projection revision overflow")]
    RevisionOverflow,
    #[error("workspace has no active text host")]
    MissingActiveHost,
    #[error("workspace history projection is stale: owner {owner}, host {host}")]
    StaleHistoryProjection { owner: u64, host: u64 },
    #[error("workspace has no retained tab projection")]
    MissingRetainedTabSession,
    #[error("retained tab projection is stale for the current workspace binding")]
    StaleRetainedTabSession,
    #[error("workspace history chrome plan was consumed more than once")]
    HistoryChromePlanConsumed,
    #[error("isolated history UI restore failed: {0}")]
    HistoryRestore(String),
    #[error(transparent)]
    Owner(#[from] WorkspaceOwnerFault),
    #[error(transparent)]
    Host(#[from] HostError),
    #[error(transparent)]
    Dialog(#[from] crate::WorkspaceDialogError),
    #[error(transparent)]
    WorkspaceScan(#[from] crate::WorkspaceScanSetupError),
    #[error("workspace dialog port is not configured")]
    MissingDialogPort,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceRejection {
    UnboundHistoryRoot,
    StagedFrameClosed,
    OwnerDropped,
    BindingChanged,
    NonText,
    OldProjection,
    ReadOnly,
    OldEditRevision,
    DialogClosed,
}

#[derive(Debug)]
pub enum WorkspaceEffectOutcome {
    Applied,
    Rejected(WorkspaceRejection),
    OperationRejected(HostError),
    Fault(WorkspaceProjectionError),
}
