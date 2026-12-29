use super::ordered::OrderedStage;
use crate::{
    FunctionalEditorHost, HistoryBinding, HostError, LeaseProvider, projection::LeaseFactory,
};
use katana_language_editor_egui::{
    BoundStageInput, ForwardedInput, InputStageKey, InputStageProvider, StageAttachments,
    StageAuthority, StageForwardError, StageProjection,
};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease as Lease, KucRootEventBatchForwarder,
};
use std::rc::Rc;

mod completion;
mod queue;
mod restore;
pub use completion::ForwardedStandaloneInput;
pub(crate) use queue::{Queue, Registration};

pub struct StandaloneGrant(Lease);

impl InputStageProvider for LeaseProvider {
    type Grant = StandaloneGrant;
    fn open_grant(grant: Self::Grant) -> StageAttachments {
        (None, grant.0)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StandaloneHistoryError {
    #[error(transparent)]
    Host(#[from] HostError),
    #[error(transparent)]
    Restore(#[from] crate::HistoryRestoreExecutionError),
}

#[derive(Debug)]
pub enum StandaloneForwardError<E> {
    Host(HostError),
    Stage(StageForwardError<E>),
}

/// 実エディターのキーを照合したホストだけが発行する。
///
/// ```no_run
/// use katana_language_editor_egui::{BoundInputSession, EguiTextCommandSurfaceEditor};
/// use kle_storybook_host::{FunctionalEditorHost, LeaseProvider};
/// fn prepare(host: FunctionalEditorHost) {
///     if let Ok(editor) = EguiTextCommandSurfaceEditor::new(LeaseProvider::new(host.clone())) {
///         let mut session = BoundInputSession::retained(editor);
///         if let Ok(key) = session.begin_session() {
///             if let Ok((_scope, projection)) = host.begin_standalone_input(key) {
///                 let _ = session.synchronize_stage(projection);
///             }
///         }
///     }
/// }
/// ```
///
/// ```compile_fail
/// use katana_language_editor_egui::InputStageKey;
/// use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease;
/// use kle_storybook_host::LeaseProvider;
/// fn raw_lease_is_not_a_grant(key: InputStageKey<LeaseProvider>, lease: EguiTextCommandSurfaceHostProjectionLease) {
///     let _ = key.seal(lease);
/// }
/// ```
pub struct StandaloneInputScope {
    ordered: Rc<OrderedStage>,
    host: FunctionalEditorHost,
    queue: Rc<Queue>,
    authority: StageAuthority<LeaseProvider>,
    binding: HistoryBinding,
    revision: u64,
    projection: u64,
}

impl FunctionalEditorHost {
    pub fn begin_standalone_input(
        &self,
        key: InputStageKey<LeaseProvider>,
    ) -> Result<(StandaloneInputScope, StageProjection<LeaseProvider>), HostError> {
        self.stage_input(key, false)
    }

    pub fn begin_ordered_input(
        &self,
        key: InputStageKey<LeaseProvider>,
    ) -> Result<(StandaloneInputScope, StageProjection<LeaseProvider>), HostError> {
        self.stage_input(key, true)
    }

    fn stage_input(
        &self,
        key: InputStageKey<LeaseProvider>,
        ordered_input: bool,
    ) -> Result<(StandaloneInputScope, StageProjection<LeaseProvider>), HostError> {
        if !Rc::ptr_eq(&self.shared(), &key.provider().host().shared()) {
            return Err(HostError::WrongProvider);
        }
        let queue = self.standalone_history.begin()?;
        let projection = self.allocate_projection_revision()?;
        let lease =
            LeaseFactory::new(self).issue_standalone_stage(projection, Rc::downgrade(&queue))?;
        let revision = self.state().revision;
        let binding = self.history_binding(self.document_identity);
        let ordered = OrderedStage::new(ordered_input.then(|| key.origin()));
        let lease = ordered.attach(lease, self, binding, projection)?;
        let (sealed, authority) = key.seal(StandaloneGrant(lease));
        Ok((
            StandaloneInputScope {
                ordered,
                host: self.clone(),
                queue,
                authority,
                binding,
                revision,
                projection,
            },
            sealed,
        ))
    }
}

impl StandaloneInputScope {
    pub fn forward<'r, F: KucRootEventBatchForwarder>(
        self,
        input: BoundStageInput<'r, '_, LeaseProvider, F>,
    ) -> Result<ForwardedStandaloneInput<'r>, StandaloneForwardError<F::Error>> {
        if !self.authority.matches(&input) {
            return Err(StandaloneForwardError::Stage(StageForwardError::Mismatch));
        }
        self.validate_source()
            .map_err(StandaloneForwardError::Host)?;
        self.queue.arm().map_err(StandaloneForwardError::Host)?;
        let port: ForwardedInput<'r, LeaseProvider> = self
            .authority
            .forward(input)
            .map_err(StandaloneForwardError::Stage)?;
        let pending = self.queue.claim().map_err(StandaloneForwardError::Host)?;
        Ok(ForwardedStandaloneInput::new(
            self.host,
            self.binding,
            (self.revision, self.projection),
            port,
            pending,
            self.queue,
            self.ordered,
        ))
    }

    fn validate_source(&self) -> Result<(), HostError> {
        validate_source(&self.host, self.revision, self.projection)
    }
}

fn validate_source(
    host: &FunctionalEditorHost,
    revision: u64,
    projection: u64,
) -> Result<(), HostError> {
    let source = host.shared();
    let state = source
        .try_borrow()
        .map_err(|_| HostError::StateBorrowConflict)?;
    if state.snapshot.revision() != revision {
        return Err(HostError::StaleRevision {
            expected: revision,
            actual: state.snapshot.revision(),
        });
    }
    if state.latest_projection_revision != projection {
        return Err(HostError::StaleProjection);
    }
    state.check_history_restore()
}
