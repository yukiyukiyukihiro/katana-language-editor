use super::{
    FunctionalRunState, InputFailure, KucInteractionActionClass, KucInteractionSelector,
    frame::ObservedFrame,
};
use crate::host_types::StorybookHost;

impl StorybookHost {
    pub(crate) fn input_click(
        &mut self,
        identity: &'static str,
        class: KucInteractionActionClass,
    ) -> Result<(), InputFailure> {
        self.input_click_observed(identity, class, |_, _| Ok(()))
    }

    pub(crate) fn input_click_observed(
        &mut self,
        identity: &'static str,
        class: KucInteractionActionClass,
        mut observe: impl FnMut(&StorybookHost, ObservedFrame<()>) -> Result<(), InputFailure>,
    ) -> Result<(), InputFailure> {
        let mut observed = self.input_observed_frame(FunctionalRunState::input(), |locator| {
            locator
                .begin_click(KucInteractionSelector::new(identity, class))
                .map(Some)
                .map_err(InputFailure::Locator)
        })?;

        loop {
            let (next, frame) = observed.into_value_and_frame();
            let fence = frame.observation_fence(self)?;
            observe(self, frame)?;
            fence.validate(self)?;
            let Some(mut step) = next else {
                return Ok(());
            };

            let mut input = FunctionalRunState::input();
            step.apply_to_raw_input_once(&mut input)
                .map_err(InputFailure::Click)?;
            observed = self.input_observed_frame(input, |locator| {
                step.advance(locator).map_err(InputFailure::Click)
            })?;
        }
    }
}
