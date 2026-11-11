#![cfg(test)]

use std::path::Path;
use std::process::{Command, Output};

const CHECK_MODES: [(&str, &str); 2] = [
    ("--interaction-check", "InteractionCheck"),
    ("--contract-check", "ContractCheck"),
];
const ORIGINAL: &str = "日x本x\n⭐️ / ☆\n";

#[test]
fn functional_checks_keep_existing_workspace_settings() -> Result<(), Box<dyn std::error::Error>> {
    for (argument, mode) in CHECK_MODES {
        check_mode_preserves_settings(argument, mode)?;
    }
    Ok(())
}

fn check_mode_preserves_settings(
    argument: &str,
    mode: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let workspace = std::fs::canonicalize(directory.path())?;
    let document = workspace.join("document.md");
    std::fs::write(&document, ORIGINAL)?;
    let expected: serde_json::Value =
        serde_json::from_slice(&seed_settings(&workspace, &document)?)?;
    let output = run_cli(argument, &workspace, None)?;
    assert_incomplete(&output, mode)?;
    assert_eq!(std::fs::read_to_string(&document)?, ORIGINAL);
    let settings = std::fs::read(workspace.join(".kle-demo/settings.json"))?;
    let settings: serde_json::Value = serde_json::from_slice(&settings)?;
    assert_eq!(settings, expected);
    assert!(workspace.join(".kle-demo/global.json").is_file());
    Ok(())
}

#[test]
fn motion_generates_media_but_reports_functional_incomplete()
-> Result<(), Box<dyn std::error::Error>> {
    let parent = tempfile::tempdir()?;
    let workspace = parent.path().join("workspace");
    std::fs::create_dir(&workspace)?;
    let original = workspace.join("document.md");
    let second = workspace.join("second.md");
    let second_body = "second document untouched\n";
    std::fs::write(&original, ORIGINAL)?;
    std::fs::write(&second, second_body)?;
    let artifact_output = parent.path().join("motion-output");
    let output = run_cli("--motion-artifact", &workspace, Some(&artifact_output))?;
    assert_incomplete(&output, "MotionArtifact")?;
    assert!(workspace.join(".kle-demo").is_dir());
    assert_eq!(std::fs::read_to_string(original)?, ORIGINAL);
    assert_eq!(std::fs::read_to_string(second)?, second_body);
    assert_synthetic_stage_index(&artifact_output)?;
    Ok(())
}

fn assert_incomplete(output: &Output, mode: &str) -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        output.status.code(),
        Some(1),
        "unexpected CLI status: {output:?}"
    );
    let stdout = std::str::from_utf8(&output.stdout)?;
    let stderr = std::str::from_utf8(&output.stderr)?;
    let diagnostics = format!("{stdout}\n{stderr}");
    let debug = format!("Incomplete({mode})");
    let display = format!("{mode} is incomplete");
    assert!(
        diagnostics.contains(&debug) || diagnostics.contains(&display),
        "{diagnostics}"
    );
    Ok(())
}

fn assert_synthetic_stage_index(output: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let index: serde_json::Value =
        serde_json::from_slice(&std::fs::read(output.join("functional-stage-index.json"))?)?;
    assert_eq!(index["schema"], "kle.functional-stage-index.v1");
    assert_eq!(index["input_origin"], "synthetic_raw_input");
    assert_eq!(
        index["stage_pairs"]
            .as_array()
            .ok_or("missing stage pairs")?
            .len(),
        5
    );
    Ok(())
}

fn seed_settings(workspace: &Path, document: &Path) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let config = workspace.join(".kle-demo");
    std::fs::create_dir_all(&config)?;
    let path = config.join("settings.json");
    let settings = serde_json::json!({
        "workspace": {
            "restore_session": true,
            "open_workspace_in_tabs": true,
            "last_workspace": workspace,
            "open_tabs": [document],
            "active_tab_idx": 0
        },
        "opaque": { "keep": [2, "x"] },
        "behavior": { "confirm_close_dirty_tab": true }
    });
    std::fs::write(&path, serde_json::to_vec(&settings)?)?;
    Ok(std::fs::read(path)?)
}

fn run_cli(
    mode: &str,
    workspace: &Path,
    artifact_output: Option<&Path>,
) -> Result<Output, Box<dyn std::error::Error>> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_kle-storybook"));
    command.arg(mode).arg("--workspace-path").arg(workspace);
    if let Some(output) = artifact_output {
        command
            .arg("--artifact-output")
            .arg(output)
            .arg("--frames")
            .arg("10");
    }
    Ok(command.output()?)
}
