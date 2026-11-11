use std::fs;

use super::super::input;
use super::{args, canonical, expected, prepare};
use crate::{
    capability_manifest::capability_manifest_test_fixtures::FixtureBuilder,
    source_closure::{
        fingerprint::sha256_hex, operational_cli::CliOptions, operational_lifecycle::run_cli,
    },
};

#[test]
fn rehashed_v1_candidate_and_baseline_tampering_cannot_become_authority() -> Result<(), String> {
    let temp = FixtureBuilder::root()?;
    prepare(temp.path())?;
    let mut diagnostic = expected(temp.path())?;
    let candidate = diagnostic
        .references
        .rows
        .iter_mut()
        .flat_map(|row| &mut row.occurrences)
        .flat_map(|occurrence| &mut occurrence.candidates)
        .next()
        .ok_or("authenticated candidate missing")?;
    candidate.raw.push(' ');
    candidate.node_sha256 = sha256_hex(candidate.raw.as_bytes());
    let reference = temp.path().join("references.json");
    let original = fs::read(&reference).map_err(|error| error.to_string())?;
    fs::write(&reference, canonical(&diagnostic.references)?).map_err(|error| error.to_string())?;
    let emit = args("emit-requirement-memberships", temp.path(), "result.json");
    assert!(matches!(run_cli(&emit), Err(error) if error.contains("SDK reconstruction")));
    assert!(!temp.path().join("result.json").exists());
    fs::write(&reference, original).map_err(|error| error.to_string())?;
    let baseline = temp.path().join("baseline.json");
    let mut bytes = fs::read(&baseline).map_err(|error| error.to_string())?;
    bytes.push(b' ');
    fs::write(&baseline, bytes).map_err(|error| error.to_string())?;
    assert!(matches!(run_cli(&emit), Err(error) if error.contains("retention pin")));
    assert!(!temp.path().join("result.json").exists());
    Ok(())
}

#[test]
fn paired_registry_locators_never_claim_authenticated_typed_membership() -> Result<(), String> {
    let temp = FixtureBuilder::root()?;
    let archive = temp.path().join("egui.crate");
    super::write_exclusive(&archive, b"not authenticated registry bytes")?;
    let mut args = args("emit-requirement-memberships", temp.path(), "result.json");
    args.extend([
        "--registry-source".into(),
        temp.path().display().to_string(),
        "--registry-archive".into(),
        archive.display().to_string(),
    ]);
    let options = CliOptions::parse(&args[1..])?;
    input::check_options(&options, "output")?;
    let observation = input::registry(&options)?;
    assert!(!observation.typed_identity_captured);
    assert_eq!(
        observation.archive_sha256,
        Some(sha256_hex(b"not authenticated registry bytes"))
    );
    assert!(matches!(
        observation.mode,
        input::RegistryMode::ExplicitLocatorsUncaptured
    ));
    Ok(())
}
