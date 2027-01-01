use super::*;

/* WHY: 境界ポートを持たない正規のリースでも、配送後の拒否と復旧を検査する。 */
struct Deferred(WorkspaceProjection);

impl WorkspaceProjection {
    pub(crate) fn deferred(
        provider: WorkspaceLeaseProvider,
    ) -> Result<Box<dyn StorybookProjection>, AppDomainError> {
        Ok(Box::new(Deferred(Self::new(
            provider,
            WorkspaceDialogLabels::english(),
        )?)))
    }
}

impl StorybookProjection for Deferred {
    fn prepare_unforwarded(&mut self) -> Result<(), AppDomainError> {
        let root = &mut self.0;
        root.cancel_unforwarded();
        root.provider.reset_prepared_activity();
        let key = root
            .session
            .begin_session()
            .map_err(AppDomainError::stage::<WorkspaceProjectionError>)?;
        let (scope, projection) = root
            .provider
            .begin_workspace_input_with_search_shortcut(
                key,
                &root.labels,
                Some(KucGlobalShortcut::new(
                    egui::Key::F,
                    egui::Modifiers::COMMAND,
                )),
            )
            .map_err(AppDomainError::WorkspaceProjection)?;
        root.session
            .synchronize_stage(projection)
            .map_err(AppDomainError::stage::<WorkspaceProjectionError>)?;
        root.scope = Some(scope);
        Ok(())
    }

    fn prepared_activity(&self) -> bool {
        self.0.prepared_activity()
    }

    fn show_current_unforwarded(&mut self, ui: &mut egui::Ui) -> Result<RootPass, AppDomainError> {
        self.0.show_current_unforwarded(ui)
    }

    fn forward_unforwarded(&mut self, frame: RootPass) -> Result<FinishedRoot, AppDomainError> {
        self.0.forward_unforwarded(frame)
    }

    fn cancel_unforwarded(&mut self) {
        self.0.cancel_unforwarded();
    }
}
