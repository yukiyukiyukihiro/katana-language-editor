#![cfg(test)]

use super::super::fixture::TestResult;
use crate::{
    HostError, search_navigation::rendered_root_tests::support::pass_results::PassResults,
};
use katana_language_editor_egui::{
    EguiTextCommandSurfaceEditorClosedFrameResult, KucRootBindingReceipt,
};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, EguiTextCommandSurfaceRootEventBatchDispatchError,
    KucUiSelectionObservation, KucUiSelectionPhase,
};
use std::{convert::Infallible, error::Error};

type ClosedResult = EguiTextCommandSurfaceEditorClosedFrameResult<
    HostError,
    EguiTextCommandSurfaceRootEventBatchDispatchError<Infallible>,
>;

pub(super) struct Pass {
    pub(super) before: KucUiSelectionObservation,
    pub(super) closed: EguiTextCommandSurfaceHostRootFrame,
    pub(super) receipt: KucRootBindingReceipt,
}

pub(super) struct ClosedPasses {
    results: PassResults<Pass, Box<dyn Error>>,
    root_identity: Option<String>,
}

impl ClosedPasses {
    pub(super) fn new() -> Self {
        Self {
            results: PassResults::default(),
            root_identity: None,
        }
    }

    pub(super) fn record(&mut self, before: KucUiSelectionObservation, result: ClosedResult) {
        let result = match result {
            Ok((closed, receipt)) => Ok(self.accept(before, closed, receipt)),
            Err(error) => Err(format!("idle editor pass: {error:?}").into()),
        };
        self.results.record(result);
    }

    pub(super) fn finish(self, completed: usize) -> TestResult<Pass> {
        Ok(self.results.finish(completed)?)
    }

    fn accept(
        &mut self,
        before: KucUiSelectionObservation,
        closed: EguiTextCommandSurfaceHostRootFrame,
        receipt: KucRootBindingReceipt,
    ) -> Pass {
        assert_correlation(&before, &closed, &receipt);
        if let Some(expected) = &self.root_identity {
            assert_eq!(receipt.root_identity(), expected);
        } else {
            self.root_identity = Some(receipt.root_identity().to_owned());
        }
        Pass {
            before,
            closed,
            receipt,
        }
    }
}

fn assert_correlation(
    before: &KucUiSelectionObservation,
    closed: &EguiTextCommandSurfaceHostRootFrame,
    receipt: &KucRootBindingReceipt,
) {
    let record = closed.record();
    assert!(receipt.consumed_once());
    assert_eq!(receipt.root_identity(), record.identity());
    assert_eq!(receipt.state_revision(), record.state_revision());
    assert_eq!(
        receipt.presentation_revision(),
        record.presentation_revision()
    );
    assert_eq!(before.phase(), KucUiSelectionPhase::BeforeInput);
    assert_eq!(
        closed.ui_selection_after_input().phase(),
        KucUiSelectionPhase::AfterInput
    );
    assert_eq!(
        before.frame_number(),
        closed.ui_selection_after_input().frame_number()
    );
}
