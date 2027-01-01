use std::path::Path;

use super::super::generic_interaction_mapping::GenericInteractionMapping;
use super::super::operational_cli::CliOptions;

pub(in crate::source_closure) fn validate(options: &CliOptions) -> Result<(), String> {
    let inputs = super::load_immutable_inputs(options)?;
    inputs
        .validated_membership
        .require_collection_ready(&inputs.manifest.canonical_binding.semantic_memberships)?;
    let mapping = GenericInteractionMapping::read(Path::new(options.one("mapping")?))?;
    mapping.enrich(&inputs.manifest.canonical_binding, &inputs.branches)?;
    println!("Total reviewed mapping validated; no consumer or host execution is attested.");
    Ok(())
}
