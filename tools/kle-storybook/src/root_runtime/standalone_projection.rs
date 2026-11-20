use super::{
    AppDomainError, FinishedRoot, IntoAppAdapterFailure, RawDebugError, RootPass,
    StorybookGenericRootForwarder, StorybookProjection, dispatch_evidence,
    validate_interactive_evidence,
};
use katana_language_editor_egui::{BoundInputSession, EguiTextCommandSurfaceEditor};
use kle_storybook_host::{FunctionalEditorHost, HostError, LeaseProvider, StandaloneInputScope};

pub(crate) struct StandaloneProjection {
    host: FunctionalEditorHost,
    session: BoundInputSession<LeaseProvider>,
    scope: Option<StandaloneInputScope>,
}

impl StandaloneProjection {
    pub(crate) fn new(host: FunctionalEditorHost) -> Result<Self, AppDomainError> {
        let editor = EguiTextCommandSurfaceEditor::new(LeaseProvider::new(host.clone()))
            .map_err(HostError::retain_error)?;
        Ok(Self::from_retained(host, editor))
    }

    pub(crate) fn from_retained(
        host: FunctionalEditorHost,
        editor: EguiTextCommandSurfaceEditor<LeaseProvider>,
    ) -> Self {
        Self {
            host,
            session: BoundInputSession::retained(editor),
            scope: None,
        }
    }
}

impl StorybookProjection for StandaloneProjection {
    fn prepare_unforwarded(&mut self) -> Result<(), AppDomainError> {
        self.cancel_unforwarded();
        let key = self
            .session
            .begin_session()
            .map_err(AppDomainError::stage::<HostError>)?;
        let (scope, projection) = self
            .host
            .begin_standalone_input(key)
            .map_err(AppDomainError::FunctionalStartup)?;
        self.session
            .synchronize_stage(projection)
            .map_err(AppDomainError::stage::<HostError>)?;
        self.scope = Some(scope);
        Ok(())
    }

    fn prepared_activity(&self) -> bool {
        false
    }

    fn show_current_unforwarded(&mut self, ui: &mut egui::Ui) -> Result<RootPass, AppDomainError> {
        self.session
            .show_current_unforwarded(ui)
            .map(RootPass::Standalone)
            .map_err(AppDomainError::stage::<HostError>)
    }

    fn forward_unforwarded(&mut self, frame: RootPass) -> Result<FinishedRoot, AppDomainError> {
        let RootPass::Standalone(frame) = frame else {
            return Err(AppDomainError::WrongStage);
        };
        let scope = self.scope.take().ok_or(AppDomainError::WrongStage)?;
        let mut forwarder = StorybookGenericRootForwarder::default();
        let pending = self
            .session
            .bind(frame, &mut forwarder)
            .map_err(AppDomainError::stage::<HostError>)?;
        let bound = scope
            .forward(pending)
            .map_err(|error| AppDomainError::StandaloneForward(RawDebugError::new(error)))?;
        let dispatch = dispatch_evidence(forwarder)?;
        validate_interactive_evidence(bound.receipt(), &dispatch)?;
        let (raw, observed) = bound
            .complete()
            .map_err(AppDomainError::StandaloneHistory)?;
        let (before, closed, receipt) = observed.into_parts();
        Ok(FinishedRoot {
            before,
            closed,
            receipt,
            dispatch,
            input: Some(raw),
        })
    }

    fn cancel_unforwarded(&mut self) {
        self.scope = None;
        self.session.cancel();
    }
}
