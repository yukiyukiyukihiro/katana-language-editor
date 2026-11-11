use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::{read_regular, write_bytes};

type ContextValidator = fn(
    &crate::source_closure::artifact_paths::ArtifactPaths,
    crate::source_closure::artifact_validator::ArtifactValidationMode,
    &crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::ValidationContext,
) -> Result<(), String>;

fn directory() -> Result<PathBuf, String> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "consumer-join-input-{}-{nonce}",
        std::process::id()
    ));
    fs::create_dir(&root).map_err(|error| error.to_string())?;
    Ok(root)
}

#[test]
fn copy_preserves_bytes_and_never_overwrites() -> Result<(), String> {
    let root = directory()?;
    let path = root.join("data.json");
    let bytes = b"{\r\n  \"unchanged\": true\r\n}\r\n";
    write_bytes(&path, bytes)?;
    assert_eq!(read_regular(&path)?, bytes);
    assert!(write_bytes(&path, b"replacement").is_err());
    assert_eq!(read_regular(&path)?, bytes);
    fs::remove_dir_all(&root).map_err(|error| error.to_string())
}

#[test]
fn input_rejects_directory_and_missing_file() -> Result<(), String> {
    let root = directory()?;
    assert!(read_regular(&root).is_err());
    assert!(read_regular(&root.join("missing")).is_err());
    fs::remove_dir_all(&root).map_err(|error| error.to_string())
}

#[cfg(unix)]
#[test]
fn input_rejects_regular_and_dangling_symlinks() -> Result<(), String> {
    let root = directory()?;
    let target = root.join("target");
    write_bytes(&target, b"original")?;
    let link = root.join("link");
    std::os::unix::fs::symlink(&target, &link).map_err(|error| error.to_string())?;
    assert!(read_regular(&link).is_err());
    let dangling = root.join("dangling");
    std::os::unix::fs::symlink(root.join("absent"), &dangling)
        .map_err(|error| error.to_string())?;
    assert!(read_regular(&dangling).is_err());
    assert_eq!(read_regular(&target)?, b"original");
    fs::remove_dir_all(&root).map_err(|error| error.to_string())
}

#[test]
fn join_cli_dispatch_requires_canonical_input() {
    let args = vec!["join-consumer-artifacts".to_string()];
    let result = crate::source_closure::operational_lifecycle::run_cli(&args);
    assert!(matches!(result, Err(error) if error.contains("missing required option --input")));
}

#[test]
fn join_cli_rejects_unverified_plan_option() {
    let args = vec![
        "join-consumer-artifacts".to_string(),
        "--plan".to_string(),
        "untrusted.json".to_string(),
    ];
    let result = crate::source_closure::operational_lifecycle::run_cli(&args);
    assert!(
        matches!(result, Err(error) if error.contains("unknown source-closure option: --plan"))
    );
}

#[test]
fn open_consumer_join_rejects_before_mapping_or_output_and_uses_one_context() -> Result<(), String>
{
    use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical as semantic;
    let context = semantic::ValidationContext::new()?;
    let f = semantic::tests::OpenFixture::load(&context)?;
    f.validated(&context)?;
    let root = directory()?;
    let options = open_join_fixture_options(&root, &f)?;
    let before = semantic::observed_baseline_decodes();
    assert!(matches!(super::publish(&options), Err(e) if e.contains("reviewed_selection_absent")));
    assert_eq!(semantic::observed_baseline_decodes(), before + 1);
    assert!(!root.join("out").exists());
    fs::remove_dir_all(root).map_err(|e| e.to_string())
}

fn open_join_fixture_options(
    root: &std::path::Path,
    f: &crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::tests::OpenFixture,
) -> Result<crate::source_closure::operational_cli::CliOptions, String> {
    let source = root.join("source.json");
    let branch = root.join("branches.json");
    let leaf = root.join("leaf.json");
    write_bytes(&source, &f.source_bytes)?;
    let mut bytes = serde_json::to_vec_pretty(&f.branches).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    write_bytes(&branch, &bytes)?;
    let mut bytes = serde_json::to_vec_pretty(&f.manifest()?).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    write_bytes(&leaf, &bytes)?;
    crate::source_closure::operational_cli::CliOptions::parse(&[
        "--input".into(),
        leaf.display().to_string(),
        "--source-closure".into(),
        source.display().to_string(),
        "--branches".into(),
        branch.display().to_string(),
        "--output-dir".into(),
        root.join("out").display().to_string(),
    ])
}

#[test]
fn nested_join_validator_borrows_same_context_without_another_decode() -> Result<(), String> {
    use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical as semantic;
    let context = semantic::ValidationContext::new()?;
    let root = directory()?;
    let before = semantic::observed_baseline_decodes();
    let original = &context as *const semantic::ValidationContext;
    let validator: ContextValidator =
        super::SourceClosureArtifactValidator::validate_for_mode_with_context;
    let result = super::ConsumerJoinPublication::publish(&root.join("out"), |staging| {
        assert_eq!(original, &context as *const semantic::ValidationContext);
        let result = validator(
            &super::ArtifactPaths::from_dir(staging),
            crate::source_closure::artifact_validator::ArtifactValidationMode::KleRelease,
            &context,
        );
        assert!(
            result.is_err(),
            "absent artifacts are not a canonical positive fixture"
        );
        assert_eq!(semantic::observed_baseline_decodes(), before);
        result
    });
    assert!(result.is_err());
    assert_eq!(semantic::observed_baseline_decodes(), before);
    assert!(!root.join("out").exists());
    fs::remove_dir_all(root).map_err(|e| e.to_string())
}
