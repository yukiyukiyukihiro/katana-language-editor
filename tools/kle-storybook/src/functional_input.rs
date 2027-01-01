use crate::functional_run::{FunctionalRunError, FunctionalRunState};
use crate::host_types::StorybookHost;
use katana_ui_core::egui::text_command_surface::{
    KucInteractionActionClass, KucInteractionLocator, KucInteractionLocatorError,
    KucInteractionRequestError, KucInteractionSelector, KucOpaqueClickContinuationError,
    KucTextSelectionContinuationError,
};
use std::{error::Error, fmt};

mod accessibility;
mod click;
mod frame;
mod keyboard;

pub(crate) use frame::ObservedFrame;

#[derive(Debug)]
pub(crate) enum InputFailure {
    Run(FunctionalRunError),
    Locator(KucInteractionLocatorError),
    Request(KucInteractionRequestError),
    Click(KucOpaqueClickContinuationError),
    TextFocus(KucTextSelectionContinuationError),
    MissingRoot,
    MultipleRootPasses,
    AccessKitTarget {
        label: &'static str,
        matches: usize,
    },
    AccessKitFocus {
        label: &'static str,
    },
    TabFocusCycle {
        label: &'static str,
        observed: Vec<egui::accesskit::NodeId>,
    },
    Effect {
        case: &'static str,
        expected: String,
        actual: String,
    },
    Observation(&'static str),
    SearchObservation(kle_storybook_host::HostError),
    WorkspaceBinding(kle_storybook_host::WorkspaceOwnerFault),
    #[cfg(test)]
    Artifact(Box<dyn Error>),
    #[cfg(feature = "native-acceptance")]
    Unicode(katana_ui_core::egui::text_command_surface::KucUnicodeColorGlyphEvidenceError),
    Io(std::io::Error),
}

impl fmt::Display for InputFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AccessKitTarget { label, matches } => {
                write!(
                    f,
                    "current AccessKit input {label:?} has {matches} enabled visible targets"
                )
            }
            Self::AccessKitFocus { label } => write!(f, "AccessKit did not focus {label:?}"),
            Self::TabFocusCycle { label, observed } => {
                write!(
                    f,
                    "Tab probe did not reach {label:?}; focus cycle: {observed:?}"
                )
            }
            Self::Effect {
                case,
                expected,
                actual,
            } => {
                write!(f, "{case}: expected {expected}, actual {actual}")
            }
            Self::Observation(reason) => write!(f, "functional observation failed: {reason}"),
            #[cfg(test)]
            Self::Artifact(error) => write!(f, "functional media artifact failed: {error}"),
            _ => write!(f, "functional input failed: {self:?}"),
        }
    }
}

impl Error for InputFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Run(e) => Some(e),
            Self::Locator(e) => Some(e),
            Self::Request(e) => Some(e),
            Self::Click(e) => Some(e),
            Self::TextFocus(e) => Some(e),
            Self::SearchObservation(e) => Some(e),
            Self::WorkspaceBinding(e) => Some(e),
            #[cfg(test)]
            Self::Artifact(e) => Some(e.as_ref()),
            #[cfg(feature = "native-acceptance")]
            Self::Unicode(error) => Some(error),
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for InputFailure {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl StorybookHost {
    pub(crate) fn input_focus_text(&mut self) -> Result<(), InputFailure> {
        let mut next = Some(self.input_frame(FunctionalRunState::input(), |locator| {
            locator.begin_text_focus().map_err(InputFailure::TextFocus)
        })?);
        while let Some(mut step) = next {
            let mut input = FunctionalRunState::input();
            step.apply_to_raw_input_once(&mut input)
                .map_err(InputFailure::TextFocus)?;
            next = self.input_frame(input, |locator| {
                step.advance(locator).map_err(InputFailure::TextFocus)
            })?;
        }
        Ok(())
    }

    pub(crate) fn input_events(&mut self, events: Vec<egui::Event>) -> Result<(), InputFailure> {
        let mut input = FunctionalRunState::input();
        input.events = events;
        self.input_frame(input, |_| Ok(()))
    }

    pub(crate) fn input_toolbar(&mut self, identity: &'static str) -> Result<(), InputFailure> {
        self.input_click(identity, KucInteractionActionClass::Toolbar)
    }

    pub(crate) fn input_search_control(
        &mut self,
        identity: &'static str,
    ) -> Result<(), InputFailure> {
        self.input_click(identity, KucInteractionActionClass::SearchControl)
    }

    pub(crate) fn input_context_open(&mut self) -> Result<(), InputFailure> {
        let input = self.input_frame(FunctionalRunState::input(), |locator| {
            let request = locator
                .request_context_open()
                .map_err(InputFailure::Locator)?;
            let mut input = FunctionalRunState::input();
            locator
                .queue_request(request, &mut input)
                .map_err(InputFailure::Request)?;
            Ok(input)
        })?;
        self.input_frame(input, |_| Ok(()))
    }
}
