use crate::app_update_fence::{AppUpdateFence, FrameRegression};
use crate::args::StorybookMode;
use crate::host_types::{STORYBOOK_VIEWPORT_HEIGHT, STORYBOOK_VIEWPORT_WIDTH, StorybookHost};
use crate::root_runtime::{RawDebugError, StorybookRootError};
use katana_language_editor_egui::KucRootBindingReceipt;
use katana_ui_core::egui::text_command_surface::KucInteractionLocator;
use std::{error::Error, fmt};

#[path = "functional_run/contract_check.rs"]
mod contract_check;
#[path = "functional_run/preparation.rs"]
mod preparation;

enum PassObserver<'a> {
    #[cfg(test)]
    Receipt,
    Locator(&'a mut dyn FnMut(&KucInteractionLocator)),
}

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
    MissingFrame,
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
            Self::MissingFrame => formatter.write_str("functional editor root frame was not produced"),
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
    #[cfg(test)]
    pub(crate) fn show_functional_pass(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Result<bool, FunctionalRunError> {
        self.show_functional_pass_impl(ui, PassObserver::Receipt)
            .map(|(claimed, _)| claimed)
    }

    pub(crate) fn show_functional_pass_with_locator(
        &mut self,
        ui: &mut egui::Ui,
        callback: &mut dyn FnMut(
            &katana_ui_core::egui::text_command_surface::KucInteractionLocator,
        ),
    ) -> Result<bool, FunctionalRunError> {
        self.show_functional_pass_impl(ui, PassObserver::Locator(callback))
            .map(|(claimed, _)| claimed)
    }

    fn show_functional_pass_impl(
        &mut self,
        ui: &mut egui::Ui,
        observer: PassObserver<'_>,
    ) -> Result<(bool, KucRootBindingReceipt), FunctionalRunError> {
        let claimed = self.prepare_functional_pass(ui.ctx())?;
        let receipt = egui::CentralPanel::default()
            .show(ui, |ui| match observer {
                #[cfg(test)]
                PassObserver::Receipt => self.show_interactive(ui),
                PassObserver::Locator(callback) => {
                    self.show_interactive_with_locator(ui, Some(callback))
                }
            })
            .inner
            .map_err(FunctionalRunError::Host)?;
        Ok((claimed, receipt))
    }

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
        let mut result = None;
        let output = context.run_ui(FunctionalRunState::input(), |ui| {
            if !matches!(result, Some(Err(_))) {
                result = Some(self.show_functional_pass_with_locator(ui, &mut |_| {}));
            }
        });
        output.drop_without_applying_deltas();
        result.ok_or(FunctionalRunError::MissingFrame)??;
        Ok(())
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
