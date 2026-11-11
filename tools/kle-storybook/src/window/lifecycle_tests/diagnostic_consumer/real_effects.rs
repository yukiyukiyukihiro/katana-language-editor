use super::{TestResult, input};
use crate::host_types_runtime::WorkspaceLifecycle;
use crate::root_runtime::{RawDebugError, StorybookGenericRootForwarder};
use katana_language_editor_egui::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame,
    EguiTextCommandSurfaceRootFactory, KucOpaqueTextSelectionContinuation,
};

mod control;
mod repeated;

pub(super) struct RealEffects {
    pub(super) workspace: WorkspaceLifecycle,
    root: EguiTextCommandSurfaceHostRoot,
    context: egui::Context,
    selected_once: bool,
}

impl RealEffects {
    pub(super) fn into_workspace(self) -> WorkspaceLifecycle {
        self.workspace
    }

    pub(super) fn new(path: &std::path::Path) -> TestResult<Self> {
        let workspace = WorkspaceLifecycle::demo(path)?;
        Self::from_workspace(workspace)
    }

    pub(super) fn from_workspace(mut workspace: WorkspaceLifecycle) -> TestResult<Self> {
        workspace.configure_search_dialog()?;
        let lease = workspace
            .provider()
            .retain_lease()
            .map_err(RawDebugError::new)?;
        let root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease)
            .map_err(RawDebugError::new)?;
        Ok(Self {
            workspace,
            root,
            context: egui::Context::default(),
            selected_once: false,
        })
    }

    pub(super) fn frame(
        &mut self,
        input: egui::RawInput,
    ) -> TestResult<EguiTextCommandSurfaceHostRootFrame> {
        let mut results = Vec::new();
        let output = self.context.run_ui(input, |ui| {
            results.push(self.root.show(ui).map_err(RawDebugError::new));
        });
        let completed = output.platform_output.num_completed_passes;
        output.drop_without_applying_deltas();
        crate::test_support_frame_results::finish(results, completed)
            .map_err(|error| Box::new(error) as Box<dyn std::error::Error>)
    }

    pub(super) fn select(&mut self, reject: bool) -> TestResult {
        if self.selected_once && !reject {
            return self.repeat_keyboard_selection();
        }
        let mut trace = self.start_selection()?;
        if reject {
            self.workspace
                .provider()
                .retain_lease()
                .map_err(RawDebugError::new)?;
        }
        loop {
            match self.selection_step(trace)? {
                Some(next) => trace = next,
                None => {
                    self.selected_once = true;
                    return Ok(());
                }
            }
        }
    }

    fn selection_step(
        &mut self,
        mut trace: KucOpaqueTextSelectionContinuation,
    ) -> TestResult<Option<KucOpaqueTextSelectionContinuation>> {
        let mut raw = input();
        trace.apply_to_raw_input_once(&mut raw)?;
        let frame = self.frame(raw)?;
        frame
            .forward_events_once(&mut StorybookGenericRootForwarder::default())
            .map_err(RawDebugError::new)?;
        let advanced = trace.advance(frame.interaction_locator());
        if let Err(error) = &advanced {
            eprintln!(
                "selection continuation failed at egui frame {}: owner={:?}, error={error:?}",
                self.context.cumulative_frame_nr(),
                self.workspace
                    .owner
                    .try_borrow()
                    .map(|owner| owner.view().active)
            );
        }
        Ok(advanced?)
    }

    pub(super) fn fault_selection(&mut self) -> TestResult<crate::root_runtime::AppDomainError> {
        let mut trace = self.start_selection()?;
        loop {
            let mut raw = input();
            trace.apply_to_raw_input_once(&mut raw)?;
            let frame = self.frame(raw)?;
            let result = self.forward_with_borrow(&frame)?;
            if let Err(error) = result {
                return Ok(error);
            }
            trace = trace
                .advance(frame.interaction_locator())?
                .ok_or("no effect fault produced")?;
        }
    }

    fn start_selection(&mut self) -> TestResult<KucOpaqueTextSelectionContinuation> {
        let frame = self.frame(input())?;
        let trace = frame.interaction_locator().begin_text_selection()?;
        frame
            .forward_events_once(&mut StorybookGenericRootForwarder::default())
            .map_err(RawDebugError::new)?;
        Ok(trace)
    }
    fn forward_with_borrow(
        &self,
        frame: &EguiTextCommandSurfaceHostRootFrame,
    ) -> TestResult<Result<(), crate::root_runtime::AppDomainError>> {
        let borrow = self.workspace.owner.try_borrow_mut()?;
        let result = frame.forward_events_once(&mut StorybookGenericRootForwarder::default());
        drop(borrow);
        Ok(result.map(|_| ()).map_err(forward_domain))
    }
}

fn forward_domain(
    error: katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventBatchForwardError<crate::root_runtime::StorybookForwardError>,
) -> crate::root_runtime::AppDomainError {
    use crate::root_runtime::IntoAppAdapterFailure;
    use katana_language_editor_egui::{
        EguiTextCommandSurfaceEditorError, HostProjectionBindingError, KucRootBindingError,
    };
    kle_storybook_host::WorkspaceProjectionError::frame_error(
        EguiTextCommandSurfaceEditorError::Binding(HostProjectionBindingError::Frame(
            KucRootBindingError::Forward(error),
        )),
    )
}
