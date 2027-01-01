use crate::app_update_fence::{AppUpdateFence, FrameRegression};
use crate::args::StorybookMode;
use crate::host_types::{STORYBOOK_VIEWPORT_HEIGHT, STORYBOOK_VIEWPORT_WIDTH, StorybookHost};
use crate::host_types_runtime::CapturedPasses;
use crate::root_runtime::{RawDebugError, StorybookRootError};
use std::{error::Error, fmt};

#[path = "functional_run/contract_check.rs"]
mod contract_check;
#[path = "functional_run/preparation.rs"]
mod preparation;

pub(crate) struct FunctionalRunState {
    fence: AppUpdateFence,
    context: egui::Context,
}

impl FunctionalRunState {
    pub(crate) fn new() -> Self {
        Self {
            fence: AppUpdateFence::new(),
            context: egui::Context::default(),
        }
    }

    pub(crate) fn claim(&mut self, frame: u64) -> Result<bool, FrameRegression> {
        self.fence.claim(frame)
    }

    pub(crate) fn context(&self) -> egui::Context {
        self.context.clone()
    }

    pub(crate) fn input() -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(
                    STORYBOOK_VIEWPORT_WIDTH as f32,
                    STORYBOOK_VIEWPORT_HEIGHT as f32,
                ),
            )),
            ..egui::RawInput::default()
        }
    }
}

#[derive(Debug)]
pub(crate) enum FunctionalRunError {
    DiagnosticProvider,
    Frame(RawDebugError<FrameRegression>),
    Host(StorybookRootError),
    AlreadyPreparedFrame,
    ScenarioFailures {
        mode: StorybookMode,
        failures: Vec<String>,
    },
    Incomplete(StorybookMode),
}

impl fmt::Display for FunctionalRunError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DiagnosticProvider => formatter.write_str(
                "functional editor requires the real workspace provider; component diagnostics are not acceptance",
            ),
            Self::Frame(error) => fmt::Display::fmt(error, formatter),
            Self::Host(error) => fmt::Display::fmt(error, formatter),
            Self::AlreadyPreparedFrame => formatter.write_str("functional editor frame preparation was already claimed"),
            Self::ScenarioFailures { mode, failures } => write!(
                formatter,
                "functional editor {mode:?} scenario failures: {}",
                failures.join("; ")
            ),
            Self::Incomplete(mode) => write!(
                formatter,
                "functional editor {mode:?} is incomplete: source-complete input/effect records and same-root native/media release acceptance remain incomplete"
            ),
        }
    }
}

impl Error for FunctionalRunError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Frame(error) => Some(error),
            Self::Host(error) => Some(error),
            _ => None,
        }
    }
}

impl StorybookHost {
    fn prepare_functional_pass(
        &mut self,
        context: &egui::Context,
    ) -> Result<bool, FunctionalRunError> {
        let claimed = self.claim_functional_frame(context.cumulative_frame_nr())?;
        if claimed {
            self.begin_workspace_update(context)
                .map_err(FunctionalRunError::Host)?;
        }
        self.advance_workspace_ui_pass(context)?;
        Ok(claimed)
    }

    pub(crate) fn probe_functional_frame(&mut self) -> Result<(), FunctionalRunError> {
        let context = self.functional_context()?;
        self.run_functional_capture(&context, FunctionalRunState::input())
            .map(|_| ())
    }

    pub(crate) fn run_functional_capture(
        &mut self,
        context: &egui::Context,
        input: egui::RawInput,
    ) -> Result<(bool, crate::root_runtime::FinishedRoot), FunctionalRunError> {
        let mut capture = CapturedPasses::default();
        let mut claimed = false;
        let mut preparation_error = None;
        let output = context.run_ui(input, |ui| {
            match self.capture_functional_pass(ui, &mut capture) {
                Ok(first) => {
                    claimed |= first;
                }
                Err(error) => {
                    preparation_error.get_or_insert(error);
                }
            }
        });
        let completed = output.platform_output.num_completed_passes;
        output.drop_without_applying_deltas();
        if let Some(error) = preparation_error {
            self.projection.cancel_unforwarded();
            return Err(error);
        }
        let (finished, _) = self
            .finish_captured(capture, completed, None)
            .map_err(FunctionalRunError::Host)?;
        Ok((claimed, finished))
    }

    pub(crate) fn capture_functional_pass(
        &mut self,
        ui: &mut egui::Ui,
        capture: &mut CapturedPasses,
    ) -> Result<bool, FunctionalRunError> {
        let claimed = self.prepare_functional_pass(ui.ctx())?;
        self.prepare_capture(ui.ctx().cumulative_frame_nr())
            .map_err(FunctionalRunError::Host)?;
        capture.run(self, ui, true);
        Ok(claimed)
    }

    pub(crate) fn run_functional_check(
        &mut self,
        mode: StorybookMode,
    ) -> Result<(), FunctionalRunError> {
        self.functional_context()?;
        if mode == StorybookMode::ContractCheck {
            Self::run_contract_preflight()?;
            return Err(FunctionalRunError::Incomplete(mode));
        }
        self.probe_functional_frame()?;
        /* WHY: 配線の表示成功を、未実装の実入力・効果・媒体の受入へ昇格しない。 */
        Err(FunctionalRunError::Incomplete(mode))
    }
}
