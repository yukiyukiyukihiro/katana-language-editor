#![cfg(test)]

pub(super) use crate::functional_input::InputFailure;
use std::error::Error;

#[derive(Debug)]
pub(super) struct ProbeErrors(pub(super) Vec<IndexedObservationError>);

type IndexedObservationError = (Option<usize>, Box<dyn Error>);

impl std::fmt::Display for ProbeErrors {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "observation errors: {:?}", self.0)
    }
}

impl Error for ProbeErrors {}

#[derive(Debug)]
pub(super) struct CombinedErrors {
    pub(super) probe: Box<dyn Error>,
    pub(super) driver: Option<InputFailure>,
}

impl std::fmt::Display for CombinedErrors {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "observation: {}; driver: {:?}",
            self.probe, self.driver
        )
    }
}

impl Error for CombinedErrors {}
