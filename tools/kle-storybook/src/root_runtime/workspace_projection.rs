use super::{
    AppDomainError, FinishedRoot, IntoAppAdapterFailure, RawDebugError, RootPass,
    StorybookGenericRootForwarder, StorybookProjection, dispatch_evidence,
    validate_interactive_evidence,
};
use katana_language_editor_egui::{BoundInputSession, EguiTextCommandSurfaceEditor};
use katana_ui_core::egui::text_command_surface::KucGlobalShortcut;
#[cfg(test)]
mod deferred;
use kle_storybook_host::{
    WorkspaceDialogLabels, WorkspaceInputScope, WorkspaceLeaseProvider, WorkspaceProjectionError,
};

pub(crate) struct WorkspaceProjection {
    session: BoundInputSession<WorkspaceLeaseProvider>,
    provider: WorkspaceLeaseProvider,
    labels: WorkspaceDialogLabels,
    scope: Option<WorkspaceInputScope>,
}

impl WorkspaceProjection {
    pub(crate) fn new(
        provider: WorkspaceLeaseProvider,
        labels: WorkspaceDialogLabels,
    ) -> Result<Self, AppDomainError> {
        let editor = EguiTextCommandSurfaceEditor::new(provider.clone())
            .map_err(WorkspaceProjectionError::retain_error)?;
        Ok(Self {
            session: BoundInputSession::retained(editor),
            provider,
            labels,
            scope: None,
        })
    }
}

impl StorybookProjection for WorkspaceProjection {
    fn prepare_unforwarded(&mut self) -> Result<(), AppDomainError> {
        self.cancel_unforwarded();
        self.provider.reset_prepared_activity();
        let key = self
            .session
            .begin_session()
            .map_err(AppDomainError::stage::<WorkspaceProjectionError>)?;
        let (scope, projection) = self
            .provider
            .begin_ordered_input(
                key,
                &self.labels,
                Some(KucGlobalShortcut::new(
                    egui::Key::F,
                    egui::Modifiers::COMMAND,
                )),
            )
            .map_err(AppDomainError::WorkspaceProjection)?;
        self.session
            .synchronize_stage(projection)
            .map_err(AppDomainError::stage::<WorkspaceProjectionError>)?;
        self.scope = Some(scope);
        Ok(())
    }

    fn prepared_activity(&self) -> bool {
        self.provider.prepared_activity()
    }

    fn show_current_unforwarded(&mut self, ui: &mut egui::Ui) -> Result<RootPass, AppDomainError> {
        self.session
            .show_current_unforwarded(ui)
            .map(RootPass::Workspace)
            .map_err(AppDomainError::stage::<WorkspaceProjectionError>)
    }

    fn forward_unforwarded(&mut self, frame: RootPass) -> Result<FinishedRoot, AppDomainError> {
        let RootPass::Workspace(frame) = frame else {
            return Err(AppDomainError::WrongStage);
        };
        let scope = self.scope.take().ok_or(AppDomainError::WrongStage)?;
        let mut forwarder = StorybookGenericRootForwarder::default();
        let pending = self
            .session
            .bind(frame, &mut forwarder)
            .map_err(AppDomainError::stage::<WorkspaceProjectionError>)?;
        let bound = scope.forward(pending).map_err(|error| {
            AppDomainError::WorkspaceHistory(Box::new(RawDebugError::new(error)))
        })?;
        let dispatch = dispatch_evidence(forwarder)?;
        validate_interactive_evidence(bound.receipt(), &dispatch)?;
        let (before, closed, receipt) = bound
            .complete_with_global_actions(dispatch.global_action_events())
            .map_err(|error| AppDomainError::WorkspaceHistory(Box::new(error)))?
            .into_parts();
        Ok(FinishedRoot {
            before,
            closed,
            receipt,
            dispatch,
            input: None,
        })
    }

    fn cancel_unforwarded(&mut self) {
        self.scope = None;
        self.session.cancel();
    }
}
