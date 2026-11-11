use super::WindowLifecycleFailure;
use crate::host_types::StorybookHost;
use crate::root_runtime::AppDomainError;
use crate::test_support_frame_results::finish;
use katana_language_editor_egui::UnforwardedKucFrame;
mod error;
pub(crate) use error::NativeFrameError;
use error::RejectedPasses;

type Passes = Vec<Result<UnforwardedKucFrame, AppDomainError>>;

#[derive(Default)]
pub(super) struct NativeCoordinator {
    context: Option<egui::Context>,
    pending: Option<PendingFrame>,
}

struct PendingFrame {
    frame: u64,
    start_pass: u64,
    results: Passes,
}

impl NativeCoordinator {
    pub(super) fn advance(
        &mut self,
        host: &mut StorybookHost,
        context: &egui::Context,
    ) -> Result<(), WindowLifecycleFailure> {
        self.check_context(context)?;
        let Some(pending) = self.pending.as_ref() else {
            return Ok(());
        };
        let current = context.cumulative_frame_nr_for(egui::ViewportId::ROOT);
        if current == pending.frame {
            return Ok(());
        }
        if pending.frame.checked_add(1) != Some(current) {
            return Err(self.reject("frame regression or gap"));
        }
        self.flush(host, context)
    }

    pub(super) fn show(
        &mut self,
        host: &mut StorybookHost,
        ui: &mut egui::Ui,
    ) -> Result<bool, WindowLifecycleFailure> {
        let context = ui.ctx();
        self.check_context(context)?;
        let (mut pending, first) = self.take_for_pass(host, context)?;
        if !Self::matches_pass(&pending, context) {
            self.pending = Some(pending);
            return Err(self.reject("non-contiguous frame or pass"));
        }
        let result = egui::CentralPanel::default()
            .show(ui, |ui| host.projection.show_current_unforwarded(ui))
            .inner;
        if result.is_err() || host.projection.prepared_activity() {
            ui.ctx().request_repaint();
        }
        pending.results.push(result);
        self.pending = Some(pending);
        Ok(first)
    }

    fn take_for_pass(
        &mut self,
        host: &mut StorybookHost,
        context: &egui::Context,
    ) -> Result<(PendingFrame, bool), WindowLifecycleFailure> {
        if let Some(pending) = self.pending.take() {
            return Ok((pending, false));
        }
        if context.current_pass_index() != 0 {
            return Err(self.reject("first pass index is not zero"));
        }
        host.prepare_input_frame(context)
            .map_err(WindowLifecycleFailure::from)?;
        Ok((
            PendingFrame {
                frame: context.cumulative_frame_nr(),
                start_pass: context.cumulative_pass_nr(),
                results: Vec::new(),
            },
            true,
        ))
    }

    fn matches_pass(pending: &PendingFrame, context: &egui::Context) -> bool {
        let index = pending.results.len();
        context.cumulative_frame_nr() == pending.frame
            && context.current_pass_index() == index
            && u64::try_from(index)
                .ok()
                .and_then(|index| pending.start_pass.checked_add(index))
                == Some(context.cumulative_pass_nr())
    }

    pub(super) fn flush_on_exit(
        &mut self,
        host: &mut StorybookHost,
    ) -> Result<(), WindowLifecycleFailure> {
        let Some(context) = self.context.clone() else {
            return Ok(());
        };
        if let Some(frame) = self.pending.as_ref().map(|pending| pending.frame) {
            if frame.checked_add(1) != Some(context.cumulative_frame_nr_for(egui::ViewportId::ROOT))
            {
                return Err(self.reject("frame not completed at exit"));
            }
            return self.flush(host, &context);
        }
        Ok(())
    }

    fn check_context(&mut self, context: &egui::Context) -> Result<(), WindowLifecycleFailure> {
        if context.viewport_id() != egui::ViewportId::ROOT {
            return Err(self.reject("non-root viewport"));
        }
        if self.context.as_ref().is_some_and(|saved| saved != context) {
            return Err(self.reject("different context"));
        }
        self.context.get_or_insert_with(|| context.clone());
        Ok(())
    }

    fn flush(
        &mut self,
        host: &mut StorybookHost,
        context: &egui::Context,
    ) -> Result<(), WindowLifecycleFailure> {
        let Some(pending) = self.pending.take() else {
            return Err(self.reject("missing pending frame"));
        };
        let Some(completed) = context
            .cumulative_pass_nr_for(egui::ViewportId::ROOT)
            .checked_sub(pending.start_pass)
            .and_then(|count| usize::try_from(count).ok())
        else {
            self.pending = Some(pending);
            return Err(self.reject("pass counter regression"));
        };
        let result = finish(pending.results, completed)
            .map_err(|error| AppDomainError::RootPasses(Box::new(error)))
            .and_then(|frame| host.projection.forward_unforwarded(frame));
        let records = host.effect_records(pending.frame);
        host.diagnostics
            .complete(records, result)
            .map_err(WindowLifecycleFailure::Host)?;
        Ok(())
    }

    fn reject(&mut self, reason: &'static str) -> WindowLifecycleFailure {
        let rejected = self.pending.take().map(|pending| {
            let recorded = pending.results.len();
            let completed = self.context.as_ref().and_then(|context| {
                context
                    .cumulative_pass_nr_for(egui::ViewportId::ROOT)
                    .checked_sub(pending.start_pass)
            });
            let errors = pending
                .results
                .into_iter()
                .enumerate()
                .filter_map(|(index, result)| result.err().map(|error| (index, error)))
                .collect();
            RejectedPasses {
                recorded,
                completed,
                errors,
            }
        });
        WindowLifecycleFailure::Coordinator(NativeFrameError { reason, rejected })
    }
}
