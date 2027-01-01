mod authenticated;
pub(crate) mod generation;
pub(crate) mod model;
mod owners;
mod scan;
mod spans;
pub(in crate::source_closure) mod typed_context;
pub(crate) mod validation;

use super::operational_cli::CliOptions;

pub(super) fn emit(options: &CliOptions) -> Result<(), String> {
    generation::emit(options)
}

pub(super) fn validate(options: &CliOptions) -> Result<(), String> {
    validation::validate(options)
}

#[cfg(test)]
#[path = "source_anchor_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "source_anchor/sdk_binding_tests.rs"]
mod sdk_binding_tests;
