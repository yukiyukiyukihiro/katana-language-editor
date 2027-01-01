use super::ConsumerArtifactRunner;
use super::consumer_artifact_model::{
    ConsumerArtifactStageRequest, EVIDENCE_MANIFEST, PLAN_SCHEMA, SourceLeafArtifactPlan,
    SourceLeafArtifactStage, current_profile_id, validate_plan,
};
use super::consumer_artifact_provenance_tests::provenance;
use katana_ui_core::egui::text_command_surface::GenericInteractionClass;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
#[path = "consumer_artifact_unicode_tests.rs"]
mod unicode_tests;
#[test]
fn consumer_artifacts_are_immutable_per_run() {
    let root = Path::new("target/acceptance/kle-storybook-consumer-artifact");
    assert_ne!(
        ConsumerArtifactRunner::run_output_dir(root, 1),
        ConsumerArtifactRunner::run_output_dir(root, 2)
    );
}
#[test]
fn source_leaf_plan_rejects_invalid_bindings() -> Result<(), Box<dyn std::error::Error>> {
    for plan in [duplicate_plan()?, unknown_plan()?, profile_drift_plan()] {
        assert!(validate_plan(plan).is_err());
    }
    Ok(())
}

#[test]
fn v1_rejects_diagnostics_without_a_scope_target() -> Result<(), Box<dyn std::error::Error>> {
    let name = super::consumer_artifact_model::interaction_name(
        GenericInteractionClass::DiagnosticsScopeActivation,
    );
    assert_eq!(name, "diagnostics_scope_activation");
    let result = validate_plan(source_plan(vec![stage("leaf-scope", name)])?);
    assert!(matches!(result, Err(error) if error.to_string().contains("scope target")));
    Ok(())
}

#[test]
fn v1_round_trips_contract_interactions() -> Result<(), Box<dyn std::error::Error>> {
    for interaction in GenericInteractionClass::FULL_EDITOR_SEQUENCE {
        let name = super::consumer_artifact_model::interaction_name(interaction);
        let validated = validate_plan(source_plan(vec![stage("leaf-roundtrip", name)])?)?;
        assert_eq!(validated.stages[0].interaction, interaction);
    }
    Ok(())
}
fn duplicate_plan() -> Result<SourceLeafArtifactPlan, Box<dyn std::error::Error>> {
    source_plan(vec![
        stage("leaf-a", "text_input"),
        stage("leaf-a", "search"),
    ])
}
fn unknown_plan() -> Result<SourceLeafArtifactPlan, Box<dyn std::error::Error>> {
    source_plan(vec![stage("leaf-a", "katana_action")])
}
fn profile_drift_plan() -> SourceLeafArtifactPlan {
    SourceLeafArtifactPlan {
        schema: PLAN_SCHEMA.to_string(),
        provenance: provenance(),
        profile_id: "unsupported-profile".to_string(),
        stages: vec![stage("leaf-a", "text_input")],
    }
}
fn source_plan(
    stages: Vec<SourceLeafArtifactStage>,
) -> Result<SourceLeafArtifactPlan, Box<dyn std::error::Error>> {
    Ok(SourceLeafArtifactPlan {
        schema: PLAN_SCHEMA.to_string(),
        provenance: provenance(),
        profile_id: current_profile_id()?.to_string(),
        stages,
    })
}
fn stage(leaf_id: &str, interaction: &str) -> SourceLeafArtifactStage {
    SourceLeafArtifactStage {
        leaf_id: leaf_id.to_string(),
        interaction: interaction.to_string(),
    }
}
#[test]
fn source_leaf_producer_writes_kuc_owned_media_and_evidence()
-> Result<(), Box<dyn std::error::Error>> {
    let root = temporary_root()?;
    let output = write_producer_artifact(&root)?;
    assert_producer_artifact(&output)?;
    fs::remove_dir_all(root)?;
    Ok(())
}
#[path = "consumer_artifact_output_tests.rs"]
mod output_tests;

fn temporary_root() -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    Ok(std::env::temp_dir().join(format!("kle-source-leaf-producer-{nonce}")))
}

fn write_producer_artifact(root: &Path) -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    let input = root.join("plan.json");
    let output = root.join("artifact");
    fs::create_dir_all(root)?;
    fs::write(&input, serde_json::to_vec(&producer_plan()?)?)?;
    ConsumerArtifactRunner::write_source_leaf_artifact(&input, &output)?;
    Ok(output)
}

fn producer_plan() -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    Ok(
        serde_json::json!({"schema": PLAN_SCHEMA, "run_id": "producer-test-run", "source_closure_sha256": format!("sha256:{}", "c".repeat(64)), "profile_fingerprint": format!("sha256:{}", "d".repeat(64)), "profile_id": current_profile_id()?, "stages": [
            {"leaf_id": "source-leaf-input", "interaction": "text_input"},
            {"leaf_id": "source-leaf-ime", "interaction": "ime_commit"}
        ]}),
    )
}

fn assert_producer_artifact(output: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let evidence: serde_json::Value =
        serde_json::from_slice(&fs::read(output.join(EVIDENCE_MANIFEST))?)?;
    let stages = evidence["stages"]
        .as_array()
        .ok_or("missing stage evidence")?;
    assert_eq!(evidence["run_id"], "producer-test-run");
    assert_eq!(
        evidence["source_closure_sha256"],
        format!("sha256:{}", "c".repeat(64))
    );
    assert_eq!(
        evidence["profile_fingerprint"],
        format!("sha256:{}", "d".repeat(64))
    );
    assert_eq!(stages.len(), 2);
    for (index, leaf) in ["source-leaf-input", "source-leaf-ime"].iter().enumerate() {
        assert_stage(&stages[index], output, leaf)?;
    }
    Ok(())
}

fn assert_stage(
    evidence: &serde_json::Value,
    output: &Path,
    leaf: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(evidence["leaf_id"], leaf);
    let media = evidence["media_path"]
        .as_str()
        .ok_or("missing media path")?;
    assert!(output.join(media).is_file());
    assert_hash(evidence, "media_sha256");
    assert_hash(evidence, "accesskit_snapshot_hash");
    Ok(())
}

fn assert_hash(evidence: &serde_json::Value, field: &str) {
    assert!(
        evidence[field]
            .as_str()
            .is_some_and(|value| value.len() == 64)
    );
}

#[test]
fn contract_plan_is_variable_length_and_distinct() {
    let stages = ConsumerArtifactRunner::contract_stage_requests();
    assert!(stages.len() > GenericInteractionClass::FULL_EDITOR_SEQUENCE.len());
    let ids = stages
        .iter()
        .map(|stage| stage.leaf_id.as_str())
        .collect::<BTreeSet<_>>();
    assert_eq!(ids.len(), stages.len());
}

#[test]
fn stage_request_preserves_opaque_leaf_identity() {
    let stage = ConsumerArtifactStageRequest::new(
        "source-leaf:opaque-fingerprint",
        GenericInteractionClass::Search,
    );
    assert_eq!(stage.leaf_id, "source-leaf:opaque-fingerprint");
    assert_eq!(stage.interaction, GenericInteractionClass::Search);
}

#[test]
fn source_leaf_plan_preserves_kuc_clipboard_class() -> Result<(), Box<dyn std::error::Error>> {
    let validated = validate_plan(source_plan(vec![stage(
        "source-leaf-clipboard",
        "clipboard",
    )])?)?;
    assert_eq!(
        validated.stages[0].interaction,
        GenericInteractionClass::Clipboard
    );
    Ok(())
}
