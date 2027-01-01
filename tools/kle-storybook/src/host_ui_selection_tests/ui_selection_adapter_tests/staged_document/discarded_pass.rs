#![cfg(test)]

use super::*;
use crate::root_runtime::StorybookGenericRootForwarder;
use katana_ui_core::egui::text_command_surface::KucUiSelectionObservation;
use kle_storybook_host::StagedDocumentFrame;

const MIN_COMPLETED_PASSES: usize = 2;

#[derive(Default)]
struct Passes {
    pending: Option<StagedDocumentFrame>,
    observations: Vec<Result<KucUiSelectionObservation, String>>,
    raw_text_counts: Vec<usize>,
}

impl Passes {
    fn show(&mut self, fixture: &mut Fixture, ui: &mut egui::Ui) {
        if let Some(previous) = self.pending.take() {
            previous.discard();
        }
        let observation = self.capture(fixture, ui);
        self.observations.push(observation);
        if ui.ctx().current_pass_index() == 0 {
            ui.ctx()
                .request_discard("staged document final-pass contract");
        }
    }

    fn capture(
        &mut self,
        fixture: &mut Fixture,
        ui: &mut egui::Ui,
    ) -> Result<KucUiSelectionObservation, String> {
        self.raw_text_counts.push(ui.input(|input| {
            input
                .events
                .iter()
                .filter(|event| matches!(event, egui::Event::Text(_)))
                .count()
        }));
        self.pending = Some(
            fixture
                .provider
                .begin_staged_document_frame()
                .map_err(|error| format!("begin staged pass: {error:?}"))?,
        );
        let (frame, receipt) = fixture
            .editor
            .show_with_closed_frame(ui, &mut StorybookGenericRootForwarder::default())
            .map_err(|error| format!("render staged pass: {error:?}"))?;
        assert!(receipt.consumed_once());
        Ok(frame.ui_selection_after_input().clone())
    }

    fn finish(self, completed: usize) -> TestResult<StagedDocumentFrame> {
        assert!(
            completed >= MIN_COMPLETED_PASSES,
            "the actual Context must discard a pass"
        );
        let first = self
            .observations
            .first()
            .ok_or("missing discarded observation")?
            .as_ref()
            .map_err(|error| error.to_owned())?;
        assert!(
            first.snapshot().is_none(),
            "discarded snapshot must not survive"
        );
        let final_observation =
            crate::test_support_frame_results::finish(self.observations, completed)
                .map_err(fixture::error)?;
        assert!(final_observation.snapshot().is_some());
        self.pending
            .ok_or_else(|| "missing final staging frame".into())
    }
}

#[test]
fn discarded_input_pass_only_commits_the_final_genuine_document_effect() -> TestResult {
    let mut fixture = Fixture::new()?;
    let before = fixture.state()?;
    let log = fixture.provider.effect_log()?;
    let (final_staging, raw_text_counts) = discarded_input(&mut fixture)?;
    assert_eq!(fixture.state()?, before);
    fixture.original_disk()?;
    assert!(matches!(
        log.drain().as_slice(),
        [WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::StagedFrameClosed,
        )]
    ));
    commit_final(&final_staging, &raw_text_counts)?;
    assert!(matches!(
        log.drain().as_slice(),
        [WorkspaceEffectOutcome::Applied]
    ));
    verify_changed(&fixture, &before)?;
    fixture.original_disk()
}

fn commit_final(staging: &StagedDocumentFrame, raw_text_counts: &[usize]) -> TestResult {
    let mut pending = staging.take()?;
    assert_eq!(
        pending.len(),
        1,
        "final staging must retain exactly one effect; raw Event::Text counts before KUC root per pass: {raw_text_counts:?}"
    );
    pending
        .pop()
        .ok_or("missing final effect")?
        .consume()
        .map_err(fixture::error)?;
    Ok(())
}

fn discarded_input(fixture: &mut Fixture) -> TestResult<(StagedDocumentFrame, Vec<usize>)> {
    let mut input = egui::RawInput {
        events: vec![egui::Event::Text(REPLACEMENT.into())],
        ..Default::default()
    };
    support::set_viewport(&mut input);
    let context = fixture.context.clone();
    let mut passes = Passes::default();
    let output = context.run_ui(input, |ui| passes.show(fixture, ui));
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    let raw_text_counts = passes.raw_text_counts.clone();
    let staging = passes.finish(completed)?;
    Ok((staging, raw_text_counts))
}
