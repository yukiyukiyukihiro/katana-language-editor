#![cfg(test)]

use super::*;
use crate::root_runtime::StorybookGenericRootForwarder;

const MIN_PASSES: usize = 2;

#[derive(Default)]
struct Passes {
    first: Option<render::Captured>,
    results: Vec<Result<(), String>>,
}

impl Passes {
    fn show(&mut self, fixture: &mut Fixture, ui: &mut egui::Ui) {
        let result = self.capture(fixture, ui);
        self.results.push(result);
        if ui.ctx().current_pass_index() == 0 {
            ui.ctx()
                .request_discard("invalidate observed history input");
        }
    }

    fn capture(&mut self, fixture: &mut Fixture, ui: &mut egui::Ui) -> Result<(), String> {
        if ui.ctx().current_pass_index() == 0 {
            let pending = fixture
                .provider
                .begin_staged_document_frame()
                .map_err(|error| format!("begin observed staging: {error:?}"))?;
            let mut forwarder = StorybookGenericRootForwarder::default();
            let draw = fixture.editor.prepare_observed_frame(ui, &mut forwarder);
            self.first = Some(
                pending
                    .show_observed(FIRST, fixture.binding, draw)
                    .map_err(|error| format!("discarded observed staging: {error:?}"))?,
            );
        } else {
            let receipt = fixture
                .editor
                .show_current_and_forward_once(ui, &mut StorybookGenericRootForwarder::default())
                .map_err(|error| format!("actual repeated pass: {error:?}"))?;
            assert!(receipt.consumed_once());
        }
        Ok(())
    }

    fn finish(self, completed: usize) -> TestResult<render::Captured> {
        assert!(
            completed >= MIN_PASSES,
            "Context must genuinely discard a pass"
        );
        crate::test_support_frame_results::finish(self.results, completed)
            .map_err(fixture::error)?;
        let first = self.first.ok_or("missing first observed frame")?;
        assert!(
            first
                .kuc_opaque_frame()
                .ui_selection_after_input()
                .snapshot()
                .is_none(),
            "discard must invalidate the first actual frame"
        );
        Ok(first)
    }
}

pub(super) fn input(fixture: &mut Fixture) -> TestResult<render::Captured> {
    let source = fixture.host.state();
    let context = fixture.context.clone();
    let mut passes = Passes::default();
    let output = context.run_ui(render::raw_input(FIRST, "a"), |ui| passes.show(fixture, ui));
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    assert_eq!(fixture.host.state(), source);
    fixture.original_disk()?;
    passes.finish(completed)
}
