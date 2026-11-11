use super::{
    FrameCapture, HostState, HostStatePair, InputFailure, KucInteractionLocator, ObservedFrame,
    Owner, StorybookHost, forwarding, inspect_final,
};
use katana_language_editor_egui::KucRootBindingReceipt;
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame;

struct ForwardedRootFrame {
    closed: EguiTextCommandSurfaceHostRootFrame,
    receipt: KucRootBindingReceipt,
    pass: (u64, usize, u64),
}

impl FrameCapture {
    fn forward(
        self,
        host: &mut StorybookHost,
        completed: usize,
    ) -> Result<ForwardedRootFrame, InputFailure> {
        let result = crate::test_support_frame_results::finish(self.results, completed)
            .map_err(|error| crate::root_runtime::AppDomainError::RootPasses(Box::new(error)))
            .and_then(|pending| host.projection.forward_unforwarded(pending));
        let records = host.effect_records(self.pass.0);
        let (closed, receipt) = host
            .diagnostics
            .complete(records, result)
            .map_err(|error| {
                InputFailure::Run(crate::functional_run::FunctionalRunError::Host(error))
            })?;
        Ok(ForwardedRootFrame {
            closed,
            receipt,
            pass: self.pass,
        })
    }
}

pub(super) fn finish_frame<T>(
    host: &mut StorybookHost,
    capture: FrameCapture,
    output: egui::FullOutput,
    context: egui::Context,
    owner: Owner,
    before: HostState,
    inspect: impl FnOnce(&KucInteractionLocator) -> Result<T, InputFailure>,
) -> Result<ObservedFrame<T>, InputFailure> {
    let accesskit = output.platform_output.accesskit_update.clone();
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    let forwarded = capture.forward(host, completed)?;
    let receipts = vec![forwarded.receipt];
    forwarding::validate(&forwarded.closed, &receipts)?;
    let observations = HostStatePair::finish(before, &owner)?;
    let value = inspect_final(&context, &forwarded.closed, inspect)?;
    Ok(ObservedFrame {
        value,
        closed: forwarded.closed,
        accesskit,
        owner,
        completed_frame: context.cumulative_frame_nr(),
        context,
        pass: forwarded.pass,
        receipts,
        observations,
    })
}
