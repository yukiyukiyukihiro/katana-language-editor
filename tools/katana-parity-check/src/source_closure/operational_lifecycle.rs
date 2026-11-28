use super::operational_cli::{CliOptions, usage};
use super::operational_generic_mapping::host_effect_plan;
use super::{functional_frame_intake, operational_generic_mapping};

mod commands;

type Handler = fn(&CliOptions) -> Result<(), String>;

struct Command {
    name: &'static str,
    accepted_options: Option<&'static [&'static str]>,
    run: Handler,
}

const fn command(
    name: &'static str,
    accepted_options: &'static [&'static str],
    run: Handler,
) -> Command {
    Command {
        name,
        accepted_options: Some(accepted_options),
        run,
    }
}

const CONSUMER_COMMANDS: &[Command] = &[
    command(
        "validate-total-mapping",
        &["input", "source-closure", "branches", "mapping"],
        operational_generic_mapping::host_workflow_total::validate,
    ),
    command(
        "emit-generic-annotation-catalog",
        &["input", "source-closure", "branches", "output"],
        operational_generic_mapping::emit_annotation_catalog,
    ),
    command(
        "enrich-leaf-manifest",
        &["input", "source-closure", "branches", "mapping", "output"],
        operational_generic_mapping::enrich_leaf_manifest,
    ),
    command(
        "emit-consumer-plan",
        &[
            "input",
            "source-closure",
            "branches",
            "mapping",
            "profile-id",
            "run-id",
            "output",
        ],
        operational_generic_mapping::emit_consumer_plan,
    ),
    command(
        "emit-host-effect-plan",
        &[
            "input",
            "source-closure",
            "branches",
            "mapping",
            "profile-id",
            "run-id",
            "output",
        ],
        operational_generic_mapping::emit_host_effect_plan,
    ),
    command(
        "select-host-effect-stage",
        &[
            "case",
            "input",
            "source-closure",
            "branches",
            "mapping",
            "profile-id",
            "run-id",
        ],
        host_effect_plan::select_stage,
    ),
    command(
        "select-host-effect-collapse",
        &[
            "input",
            "source-closure",
            "branches",
            "mapping",
            "profile-id",
            "run-id",
        ],
        host_effect_plan::select_collapse,
    ),
    command(
        "validate-host-effect-plan",
        &[
            "input",
            "source-closure",
            "branches",
            "mapping",
            "profile-id",
            "run-id",
            "plan",
        ],
        operational_generic_mapping::validate_host_effect_plan,
    ),
    command(
        "validate-host-effect-binding",
        &[
            "input",
            "source-closure",
            "branches",
            "mapping",
            "profile-id",
            "run-id",
            "plan",
            "record",
            "artifact-dir",
        ],
        operational_generic_mapping::validate_host_effect_binding,
    ),
    command(
        "emit-host-effect-binding",
        &[
            "input",
            "source-closure",
            "branches",
            "mapping",
            "profile-id",
            "run-id",
            "leaf-id",
            "artifact-dir",
            "plan",
            "output",
        ],
        operational_generic_mapping::emit_host_effect_binding,
    ),
    command(
        "validate-consumer-artifact",
        &[
            "input",
            "source-closure",
            "branches",
            "mapping",
            "profile-id",
            "run-id",
            "artifact-dir",
        ],
        operational_generic_mapping::validate_consumer_artifact,
    ),
    command(
        "validate-functional-frames",
        &["artifact-dir"],
        functional_frame_intake::validate,
    ),
    command(
        "functional-source-binding",
        &["artifact-dir", "operation"],
        functional_frame_intake::bind,
    ),
    command(
        "join-consumer-artifacts",
        &[
            "input",
            "source-closure",
            "branches",
            "mapping",
            "run-id",
            "macos-artifact",
            "windows-artifact",
            "linux-artifact",
            "output-dir",
        ],
        operational_generic_mapping::join_consumer_artifacts,
    ),
];

pub(super) fn run_cli(args: &[String]) -> Result<(), String> {
    let Some(operation) = args.first().map(String::as_str) else {
        return Err(usage().into());
    };
    let options = CliOptions::parse(&args[1..])?;
    let command = commands::SOURCE_COMMANDS
        .iter()
        .chain(CONSUMER_COMMANDS)
        .find(|command| command.name == operation)
        .ok_or_else(|| format!("unknown source-closure operation: {operation}\n{}", usage()))?;
    if let Some(accepted_options) = command.accepted_options {
        options.reject_unknown(accepted_options)?;
    }
    (command.run)(&options)
}

#[cfg(test)]
#[path = "requirement_reference_catalog/operational_lifecycle_tests.rs"]
mod tests;
