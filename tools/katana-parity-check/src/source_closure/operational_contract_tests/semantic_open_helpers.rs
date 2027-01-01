use super::super::super::operational_input::SourceClosureInput;
use super::super::super::operational_publication::publish;
use super::fixture::StagingFixture;
use std::fs;

pub(super) fn assert_published_paths(
    published: &std::path::Path,
    canonical_root: &std::path::Path,
) {
    assert_eq!(
        published,
        canonical_root.join(format!(
            "v0-1-0/source-closure-input/{}",
            super::super::super::operational_input::FIXED_KATANA_REVISION
        ))
    );
    assert!(published.join("source-closure-input.json").is_file());
    assert!(published.join("artifacts/source-closure.json").is_file());
    assert!(!published.join(".tmp").exists());
}

pub(super) fn change_published_timestamp(
    published: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut value: serde_json::Value =
        serde_json::from_slice(&fs::read(published.join("source-closure-input.json"))?)?;
    value["root"]["generated_at_utc"] = serde_json::json!("2026-08-22T00:00:00Z");
    let changed: SourceClosureInput = serde_json::from_value(value)?;
    fs::write(
        published.join("source-closure-input.json"),
        changed.canonical_json_bytes()?,
    )?;
    Ok(())
}

pub(super) fn stage_open_materialized(
    staging: &std::path::Path,
    open: &super::super::super::requirement_reference_catalog::semantic_membership::canonical::tests::OpenFixture,
) -> Result<(), Box<dyn std::error::Error>> {
    let directory = staging.join("materialized");
    fs::create_dir(&directory)?;
    fs::write(directory.join("source-closure.json"), &open.source_bytes)?;
    super::super::super::operational_output::write_canonical_json(
        &directory.join("branch-catalog.json"),
        &open.branches,
    )?;
    super::super::super::operational_output::write_canonical_json(
        &directory.join("leaf-manifest.json"),
        &open.manifest()?,
    )?;
    Ok(())
}

pub(super) fn assert_existing_open_output_preserved(
    fixture: &StagingFixture,
    verified: &super::super::super::operational_loader::VerifiedSourceClosureInput,
    canonical_root: &std::path::Path,
    destination: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let before =
        super::super::super::operational_publication_fingerprint::evidence_tree_fingerprint_for(
            destination,
        )?;
    let result = publish(&fixture.staging, &fixture.input, verified, canonical_root);
    assert!(matches!(result, Err(e) if e.contains("reviewed_selection_absent")));
    assert_eq!(
        before,
        super::super::super::operational_publication_fingerprint::evidence_tree_fingerprint_for(
            destination
        )?
    );
    Ok(())
}
