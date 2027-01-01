use super::{ConsumerArtifactRunner, producer_plan};
use std::fs;

#[test]
fn source_leaf_producer_refuses_existing_output_without_mutating_it()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let root = directory.path();
    let input = root.join("plan.json");
    let output = root.join("nested/artifact");
    fs::create_dir_all(&output)?;
    fs::write(output.join("sentinel"), b"keep")?;
    fs::write(&input, serde_json::to_vec(&producer_plan()?)?)?;
    let error = ConsumerArtifactRunner::write_source_leaf_artifact(&input, &output)
        .err()
        .ok_or("existing output was reused")?;
    assert!(error.to_string().starts_with("refusing to overwrite"));
    assert_eq!(fs::read(output.join("sentinel"))?, b"keep");
    assert_eq!(
        fs::read_dir(output)?.collect::<Result<Vec<_>, _>>()?.len(),
        1
    );
    Ok(())
}

#[test]
fn source_leaf_producer_does_not_publish_invalid_plan() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let root = directory.path();
    let input = root.join("plan.json");
    let output = root.join("nested/artifact");
    let mut plan = producer_plan()?;
    plan["profile_id"] = serde_json::json!("unsupported-profile");
    fs::write(&input, serde_json::to_vec(&plan)?)?;
    let error = ConsumerArtifactRunner::write_source_leaf_artifact(&input, &output)
        .err()
        .ok_or("invalid plan was accepted")?;
    assert!(error.to_string().contains("does not match this runner"));
    assert!(!root.join("nested").exists());
    Ok(())
}
