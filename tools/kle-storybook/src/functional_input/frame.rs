use super::{InputFailure, KucInteractionLocator};
use crate::host_types::StorybookHost;
use katana_language_editor_egui::{KucRootBindingReceipt, UnforwardedKucFrame};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame;
use katana_ui_core::egui::{OpaqueRootArtifactReceipt, OpaqueRootArtifactReceiptWriter};
use kle_storybook_host::WorkspaceAppOwner;
use std::{cell::RefCell, error::Error, path::Path, rc::Rc};
mod completion;
mod forwarding;
use completion::finish_frame;
mod host_state;
mod observation_fence;
mod transfer;
#[cfg(test)]
mod two_stage_tests;
#[cfg(feature = "native-acceptance")]
mod unicode;
use host_state::{HostState, HostStatePair};

type Owner = Rc<RefCell<WorkspaceAppOwner>>;

pub(crate) struct ObservedFrame<T> {
    pub(crate) value: T,
    pub(crate) accesskit: Option<egui::accesskit::TreeUpdate>,
    closed: EguiTextCommandSurfaceHostRootFrame,
    owner: Owner,
    context: egui::Context,
    completed_frame: u64,
    pass: (u64, usize, u64),
    receipts: Vec<KucRootBindingReceipt>,
    observations: HostStatePair,
}

impl<T> ObservedFrame<T> {
    #[cfg(test)]
    pub(crate) fn into_closed(self) -> EguiTextCommandSurfaceHostRootFrame {
        self.closed
    }

    #[cfg(test)]
    pub(crate) fn root_identity(&self) -> Option<&str> {
        self.receipts.first().map(|receipt| receipt.root_identity())
    }

    pub(crate) fn dimensions(&self) -> (u32, u32) {
        let dimensions = self.closed.record().dimensions();
        (dimensions.width(), dimensions.height())
    }

    pub(crate) fn write_artifact(
        self,
        host: &StorybookHost,
        output: &Path,
        stage: &str,
    ) -> Result<OpaqueRootArtifactReceipt, Box<dyn Error>> {
        self.validate_binding(host)?;
        eprintln!("functional media stage={stage} pass={:?}", self.pass);
        forwarding::prepare(output, stage)?;
        let artifact = OpaqueRootArtifactReceiptWriter::new().write(&self.closed, output, stage)?;
        forwarding::write(output, stage, &artifact, &self.receipts, &self.observations)?;
        Ok(artifact)
    }

    fn validate_binding(&self, host: &StorybookHost) -> Result<(), InputFailure> {
        let workspace = host.workspace.as_ref().ok_or(InputFailure::MissingRoot)?;
        let context = host.functional_context().map_err(InputFailure::Run)?;
        if !Rc::ptr_eq(&workspace.owner, &self.owner)
            || context != self.context
            || context.cumulative_frame_nr() != self.completed_frame
        {
            return Err(InputFailure::Observation("foreign or stale media frame"));
        }
        if host_state::capture(&self.owner)? != self.observations.after {
            return Err(InputFailure::Observation(
                "host state changed after observed frame",
            ));
        }
        forwarding::validate(&self.closed, &self.receipts)?;
        Ok(())
    }
}

impl StorybookHost {
    pub(crate) fn input_observed_frame<T>(
        &mut self,
        input: egui::RawInput,
        inspect: impl FnOnce(&KucInteractionLocator) -> Result<T, InputFailure>,
    ) -> Result<ObservedFrame<T>, InputFailure> {
        let context = self.functional_context().map_err(InputFailure::Run)?;
        context.enable_accesskit();
        let owner = self
            .workspace
            .as_ref()
            .map(|workspace| Rc::clone(&workspace.owner))
            .ok_or(InputFailure::MissingRoot)?;
        let before = host_state::capture(&owner)?;
        self.prepare_input_frame(&context)
            .map_err(InputFailure::Run)?;
        let mut capture = FrameCapture {
            results: Vec::new(),
            pass: (0, 0, 0),
        };
        let output = context.run_ui(input, |ui| capture.run(self, ui));
        finish_frame(self, capture, output, context, owner, before, inspect)
    }

    pub(crate) fn input_frame<T>(
        &mut self,
        input: egui::RawInput,
        inspect: impl FnOnce(&KucInteractionLocator) -> Result<T, InputFailure>,
    ) -> Result<T, InputFailure> {
        self.input_observed_frame(input, inspect)
            .map(|frame| frame.value)
    }
}

struct FrameCapture {
    results: Vec<Result<UnforwardedKucFrame, crate::root_runtime::AppDomainError>>,
    pass: (u64, usize, u64),
}

impl FrameCapture {
    fn run(&mut self, host: &mut StorybookHost, ui: &mut egui::Ui) {
        self.pass = (
            ui.ctx().cumulative_frame_nr(),
            ui.ctx().current_pass_index(),
            ui.ctx().cumulative_pass_nr(),
        );
        eprintln!("functional input root pass={:?}", self.pass);
        let result = egui::CentralPanel::default()
            .show(ui, |ui| host.projection.show_current_unforwarded(ui))
            .inner;
        self.results.push(result);
    }
}

fn inspect_final<T>(
    context: &egui::Context,
    closed: &EguiTextCommandSurfaceHostRootFrame,
    inspect: impl FnOnce(&KucInteractionLocator) -> Result<T, InputFailure>,
) -> Result<T, InputFailure> {
    /* WHY: 最終layoutのlocatorだけを渡し、観測callback自身によるframe失効も拒否する。 */
    let before = observation_epoch(context);
    let result = inspect(closed.interaction_locator())?;
    if observation_epoch(context) != before {
        return Err(InputFailure::MultipleRootPasses);
    }
    Ok(result)
}

fn observation_epoch(context: &egui::Context) -> (u64, u64, usize) {
    (
        context.cumulative_frame_nr(),
        context.cumulative_pass_nr(),
        context.output(|output| output.request_discard_reasons.len()),
    )
}
