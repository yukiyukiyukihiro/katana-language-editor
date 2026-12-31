use super::{StorybookHost, WorkspaceDiagnosticConsumer, WorkspaceLifecycle};
use crate::host_types::StorybookProjectionProvider;
use crate::root_runtime::{
    AppDomainError, InjectedProjection, StandaloneProjection, StorybookProjection,
    StorybookRootError, WorkspaceProjection,
};
use katana_ui_core::egui::text_command_surface::FullTextCommandSurfaceScenarioId;
#[cfg(test)]
use std::io::Write;
use std::path::Path;

impl StorybookHost {
    #[cfg(test)]
    pub(crate) fn standalone_from_retained(
        host: kle_storybook_host::FunctionalEditorHost,
        editor: katana_language_editor_egui::EguiTextCommandSurfaceEditor<
            kle_storybook_host::LeaseProvider,
        >,
    ) -> Self {
        Self::assembled(
            Box::new(StandaloneProjection::from_retained(host, editor)),
            None,
            WorkspaceDiagnosticConsumer::new(Box::new(std::io::sink())),
        )
    }
    pub(crate) fn functional() -> Result<Self, StorybookRootError> {
        let mut diagnostics = default_diagnostics();
        let projection = diagnostics.boundary(Vec::new(), || {
            let host = kle_storybook_host::FunctionalEditorHost::new()
                .map_err(AppDomainError::FunctionalStartup)?;
            StandaloneProjection::new(host)
        })?;
        Ok(Self::assembled(Box::new(projection), None, diagnostics))
    }

    pub(crate) fn functional_workspace(directory: &Path) -> Result<Self, StorybookRootError> {
        let mut diagnostics = default_diagnostics();
        let result = WorkspaceLifecycle::demo(directory).map_err(AppDomainError::WorkspaceStartup);
        let workspace = diagnostics.complete(Vec::new(), result)?;
        Self::assemble_workspace(workspace, diagnostics)
    }

    pub(crate) fn with_workspace(
        workspace: WorkspaceLifecycle,
    ) -> Result<Self, StorybookRootError> {
        let diagnostics = default_diagnostics();
        Self::assemble_workspace(workspace, diagnostics)
    }

    #[cfg(test)]
    pub(crate) fn with_workspace_and_diagnostic_writer(
        workspace: WorkspaceLifecycle,
        writer: Box<dyn Write>,
    ) -> Result<Self, StorybookRootError> {
        Self::assemble_workspace(workspace, WorkspaceDiagnosticConsumer::new(writer))
    }

    fn assemble_workspace(
        mut workspace: WorkspaceLifecycle,
        mut diagnostics: WorkspaceDiagnosticConsumer,
    ) -> Result<Self, StorybookRootError> {
        /* WHY: 最初のI/O前にbootstrapと全effectを移し、後方Faultも終端判断に含める。 */
        let records = workspace.constructor_records();
        let projection = diagnostics.boundary(records, || {
            workspace
                .configure_search_dialog()
                .map_err(AppDomainError::WorkspaceStartup)?;
            WorkspaceProjection::new(
                workspace.provider(),
                kle_storybook_host::WorkspaceDialogLabels::english(),
            )
        })?;
        let mut host = Self::assembled(Box::new(projection), Some(workspace), diagnostics);
        /* WHY: 同じownerのproviderを構築できた場合だけ、functional更新状態を保持する。 */
        host.functional_run = Some(crate::functional_run::FunctionalRunState::new());
        Ok(host)
    }

    fn assembled(
        projection: Box<dyn StorybookProjection>,
        workspace: Option<WorkspaceLifecycle>,
        diagnostics: WorkspaceDiagnosticConsumer,
    ) -> Self {
        Self {
            projection,
            workspace,
            diagnostics,
            functional_run: None,
            #[cfg(test)]
            stages: Vec::new(),
        }
    }

    pub(crate) fn new() -> Result<Self, StorybookRootError> {
        Self::for_scenario(FullTextCommandSurfaceScenarioId::WorkspaceTabs)
    }

    pub(crate) fn for_scenario(
        scenario_id: FullTextCommandSurfaceScenarioId,
    ) -> Result<Self, StorybookRootError> {
        let mut diagnostics = default_diagnostics();
        let (projection, stages) = diagnostics.boundary(Vec::new(), || {
            let (provider, stages) = StorybookProjectionProvider::for_scenario(scenario_id)
                .map_err(AppDomainError::ScenarioStartup)?;
            Ok((InjectedProjection::new(provider)?, stages))
        })?;
        let host = Self::assembled(Box::new(projection), None, diagnostics);
        #[cfg(test)]
        let host = Self { stages, ..host };
        #[cfg(not(test))]
        let _ = stages;
        Ok(host)
    }
}

#[cfg(not(test))]
fn default_diagnostics() -> WorkspaceDiagnosticConsumer {
    WorkspaceDiagnosticConsumer::new(Box::new(std::io::stderr()))
}

#[cfg(test)]
fn default_diagnostics() -> WorkspaceDiagnosticConsumer {
    /* WHY: stderr直書きはlibtestの結果行へ割り込む。診断を同じテストの出力として捕捉させる。 */
    struct CapturedDiagnostics;

    impl Write for CapturedDiagnostics {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            let message = std::str::from_utf8(bytes)
                .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
            eprint!("{message}");
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            std::io::stderr().flush()
        }
    }

    WorkspaceDiagnosticConsumer::new(Box::new(CapturedDiagnostics))
}
