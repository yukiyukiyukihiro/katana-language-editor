use super::args::{StorybookArgs, StorybookMode};
use katana_ui_core::egui::text_command_surface::FullTextCommandSurfaceMotionPlan;
use std::path::PathBuf;

#[test]
fn media_motion_uses_named_stages_without_default_workspace_consent() -> Result<(), String> {
    let implicit = StorybookArgs::parse(["--motion-artifact"].into_iter().map(str::to_owned))?;
    assert!(!implicit.workspace_is_explicit());
    assert_eq!(
        implicit.resolved_frames(),
        crate::functional_cases::PreparedMedia::stage_count()
    );
    Ok(())
}

#[test]
fn parses_interaction_check() -> Result<(), String> {
    let args = StorybookArgs::parse(["--interaction-check"].into_iter().map(str::to_string))?;
    assert_eq!(args.mode, StorybookMode::InteractionCheck);
    Ok(())
}

#[test]
fn resolves_default_motion_sequence_output() -> Result<(), String> {
    let args = StorybookArgs::parse(["--motion-artifact"].into_iter().map(str::to_string))?;
    assert_eq!(args.mode, StorybookMode::MotionArtifact);
    assert!(
        args.resolved_artifact_output()
            .ends_with("kle-storybook-motion-artifact")
    );
    Ok(())
}

#[test]
fn rejects_removed_aliases() {
    for alias in ["--live-acceptance-artifact", "--emoji-check"] {
        let result = StorybookArgs::parse([alias].into_iter().map(str::to_string));
        assert!(matches!(result, Err(error) if error.contains("unknown KLE Storybook argument")));
    }
}

#[test]
fn interactive_frames_are_explicit_and_positive() -> Result<(), String> {
    let default_args = StorybookArgs::parse(std::iter::empty())?;
    assert_eq!(default_args.interactive_frame_limit(), None);
    let explicit = StorybookArgs::parse(
        ["--interactive", "--frames", "1"]
            .into_iter()
            .map(str::to_string),
    )?;
    assert_eq!(explicit.interactive_frame_limit(), Some(1));
    Ok(())
}

#[test]
fn rejects_zero_interactive_frames() {
    let result = StorybookArgs::parse(
        ["--interactive", "--frames", "0"]
            .into_iter()
            .map(str::to_string),
    );
    assert!(matches!(result, Err(error) if error.contains("greater than 0")));
}

#[test]
fn parses_consumer_artifact_plan_input() -> Result<(), String> {
    let args = StorybookArgs::parse(
        [
            "--consumer-artifact-plan",
            "--consumer-plan-input",
            "plan.json",
            "--artifact-output",
            "out",
        ]
        .into_iter()
        .map(str::to_string),
    )?;
    assert_eq!(args.mode, StorybookMode::ConsumerArtifactPlan);
    assert_eq!(
        args.required_consumer_plan_input()?,
        &PathBuf::from("plan.json")
    );
    assert_eq!(args.resolved_artifact_output(), PathBuf::from("out"));
    Ok(())
}

#[test]
fn workspace_path_is_explicit_and_shared_by_functional_modes() -> Result<(), String> {
    for mode in [
        "--interactive",
        "--interaction-check",
        "--contract-check",
        "--motion-artifact",
    ] {
        let args = StorybookArgs::parse(
            [mode, "--workspace-path", "workspace with spaces"]
                .into_iter()
                .map(str::to_owned),
        )?;
        assert_eq!(
            args.workspace_path(),
            std::path::Path::new("workspace with spaces")
        );
    }
    let defaults = StorybookArgs::parse(std::iter::empty())?;
    assert_eq!(
        defaults.workspace_path(),
        std::path::Path::new("target/kle-storybook-workspace")
    );
    Ok(())
}

#[test]
fn workspace_path_rejects_missing_and_empty_values() {
    for options in [vec!["--workspace-path"], vec!["--workspace-path", ""]] {
        assert!(StorybookArgs::parse(options.into_iter().map(str::to_owned)).is_err());
    }
}

#[test]
fn component_diagnostics_are_separate_cli_modes() -> Result<(), String> {
    for (option, expected) in [
        (
            "--component-diagnostic-check",
            StorybookMode::ComponentDiagnosticCheck,
        ),
        (
            "--component-diagnostic-motion",
            StorybookMode::ComponentDiagnosticMotion,
        ),
        (
            "--component-diagnostic-smoke",
            StorybookMode::ComponentDiagnosticSmoke,
        ),
    ] {
        let args = StorybookArgs::parse([option].into_iter().map(str::to_owned))?;
        assert_eq!(args.mode, expected);
        if expected == StorybookMode::ComponentDiagnosticMotion {
            assert_eq!(
                args.resolved_frames(),
                FullTextCommandSurfaceMotionPlan::minimum_frame_count() * 2
            );
        }
    }
    Ok(())
}

#[test]
fn functional_case_requires_explicit_workspace_and_functional_mode() {
    for options in [
        vec!["--interaction-check", "--functional-case", "bold-history"],
        vec![
            "--interactive",
            "--workspace-path",
            "workspace",
            "--functional-case",
            "bold-history",
        ],
        vec![
            "--component-diagnostic-motion",
            "--workspace-path",
            "workspace",
            "--functional-case",
            "bold-history",
        ],
        vec![
            "--interaction-check",
            "--workspace-path",
            "workspace",
            "--functional-case",
            "missing",
        ],
    ] {
        assert!(StorybookArgs::parse(options.into_iter().map(str::to_owned)).is_err());
    }
}

#[test]
fn functional_case_is_an_explicit_typed_input_procedure_not_a_completion_mode() -> Result<(), String>
{
    let args = StorybookArgs::parse(
        [
            "--interaction-check",
            "--workspace-path",
            "workspace",
            "--functional-case",
            "bold-history",
        ]
        .into_iter()
        .map(str::to_owned),
    )?;
    assert_eq!(
        args.functional_case(),
        Some(crate::functional_cases::FunctionalCase::BoldHistory)
    );
    assert_eq!(args.mode, StorybookMode::InteractionCheck);
    Ok(())
}

mod preflight;
