#[path = "semantic_membership/baseline_pin.rs"]
mod baseline_pin;
#[path = "semantic_membership/canonical.rs"]
pub(in crate::source_closure) mod canonical;
#[path = "semantic_membership/fixed_baseline.rs"]
mod fixed_baseline;
#[path = "semantic_membership/generation.rs"]
mod generation;
#[path = "semantic_membership/identity.rs"]
mod identity;
#[path = "semantic_membership/input.rs"]
mod input;
#[path = "semantic_membership/ledger.rs"]
mod ledger;
#[path = "semantic_membership/model.rs"]
mod model;
#[path = "semantic_membership/projection.rs"]
mod projection;
#[path = "semantic_membership/retention.rs"]
mod retention;
#[path = "semantic_membership/supplemental.rs"]
mod supplemental;
#[path = "semantic_membership/validation.rs"]
mod validation;

use std::{fs, path::Path};

use crate::source_closure::operational_cli::CliOptions;

pub(super) fn emit(options: &CliOptions) -> Result<(), String> {
    input::check_options(options, "output")?;
    let diagnostic = generation::reconstruct(options)?;
    super::generation::write_exclusive(
        Path::new(options.one("output")?),
        &super::generation::canonical(&diagnostic)?,
    )
}

pub(super) fn validate(options: &CliOptions) -> Result<(), String> {
    input::check_options(options, "catalog")?;
    let bytes = fs::read(options.one("catalog")?)
        .map_err(|error| format!("read membership diagnostic: {error}"))?;
    let expected = generation::reconstruct(options)?;
    validation::compare(&bytes, &expected)
}

#[cfg(test)]
#[path = "semantic_membership/tests.rs"]
mod tests;
