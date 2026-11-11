use std::{fs, path::Path};

use super::{
    super::{generation, model::Catalog},
    sdk_fixture::{Fixture, ROOT},
};
use crate::{
    capability_manifest::capability_manifest_test_fixtures::FixtureBuilder,
    source_closure::operational_lifecycle::run_cli,
};

#[test]
fn real_dispatch_emits_validates_and_refuses_to_overwrite_for_both_root_modes() -> Result<(), String>
{
    let fixture = Fixture::load()?;
    let temp = FixtureBuilder::root()?;
    generation::write_exclusive(&temp.path().join("closure.json"), &fixture.closure_bytes)?;
    generation::write_exclusive(&temp.path().join("anchors.json"), &fixture.anchor_bytes)?;
    for explicit in [false, true] {
        assert_dispatch_round_trip(&fixture, temp.path(), explicit)?;
    }
    Ok(())
}

#[test]
fn actual_dispatch_rejects_unknown_duplicate_and_artifact_authored_roots() -> Result<(), String> {
    assert_unknown_and_duplicate_options_reject();
    let fixture = Fixture::load()?;
    let temp = FixtureBuilder::root()?;
    generation::write_exclusive(&temp.path().join("closure.json"), &fixture.closure_bytes)?;
    generation::write_exclusive(&temp.path().join("anchors.json"), &fixture.anchor_bytes)?;
    let mut catalog = fixture.catalog;
    catalog.root.katana_revision = temp.path().display().to_string();
    generation::write_exclusive(
        &temp.path().join("forged.json"),
        &generation::canonical(&catalog)?,
    )?;
    assert!(
        run_cli(&arguments(
            "validate-requirement-references",
            temp.path(),
            "forged.json",
            false
        ))
        .is_err()
    );
    assert_wrong_root_rejects(temp.path());
    Ok(())
}

#[test]
fn exclusive_writer_refuses_existing_directory_and_preserves_existing_bytes() -> Result<(), String>
{
    let temp = FixtureBuilder::root()?;
    let path = temp.path().join("output.json");
    generation::write_exclusive(&path, b"original")?;
    assert!(generation::write_exclusive(&path, b"replacement").is_err());
    assert_eq!(
        fs::read(&path).map_err(|error| error.to_string())?,
        b"original"
    );
    assert!(generation::write_exclusive(temp.path(), b"replacement").is_err());
    Ok(())
}

#[cfg(unix)]
#[test]
fn exclusive_output_does_not_follow_a_dangling_symlink() -> Result<(), String> {
    let temp = FixtureBuilder::root()?;
    let link = temp.path().join("link.json");
    let target = temp.path().join("target.json");
    std::os::unix::fs::symlink(&target, &link).map_err(|error| error.to_string())?;
    assert!(generation::write_exclusive(&link, b"replacement").is_err());
    assert!(fs::symlink_metadata(&target).is_err());
    Ok(())
}

fn arguments(operation: &str, directory: &Path, name: &str, explicit: bool) -> Vec<String> {
    let mut args = vec![
        operation.into(),
        "--source-closure".into(),
        directory.join("closure.json").display().to_string(),
        "--anchor-catalog".into(),
        directory.join("anchors.json").display().to_string(),
    ];
    args.extend([
        if operation == "emit-requirement-references" {
            "--output"
        } else {
            "--catalog"
        }
        .into(),
        directory.join(name).display().to_string(),
    ]);
    if explicit {
        let root = std::env::var("KATANA_REPO").unwrap_or_else(|_| ROOT.into());
        args.extend(["--katana-repo".into(), root]);
    }
    args
}

fn assert_dispatch_round_trip(
    fixture: &Fixture,
    directory: &Path,
    explicit: bool,
) -> Result<(), String> {
    let name = if explicit {
        "explicit.json"
    } else {
        "default.json"
    };
    let emit = arguments("emit-requirement-references", directory, name, explicit);
    run_cli(&emit)?;
    let path = directory.join(name);
    let bytes = fs::read(&path).map_err(|error| error.to_string())?;
    assert_catalog_matches_fixture(fixture, &bytes)?;
    assert_dispatch_output_is_valid(directory, name, explicit)?;
    assert_emit_refuses_overwrite(&emit, &path, &bytes)
}

fn assert_unknown_and_duplicate_options_reject() {
    let unknown = ["emit-requirement-references", "--source", "fake"].map(str::to_string);
    assert!(
        matches!(run_cli(&unknown), Err(error) if error.contains("unknown source-closure option"))
    );
    let duplicate = [
        "validate-requirement-references",
        "--katana-repo",
        "one",
        "--katana-repo",
        "two",
    ]
    .map(str::to_string);
    assert!(matches!(run_cli(&duplicate), Err(error) if error.contains("must occur exactly once")));
}

fn assert_wrong_root_rejects(directory: &Path) {
    let mut wrong_root = arguments(
        "validate-requirement-references",
        directory,
        "forged.json",
        false,
    );
    wrong_root.extend(["--katana-repo".into(), directory.display().to_string()]);
    assert!(run_cli(&wrong_root).is_err());
}

fn assert_dispatch_output_is_valid(
    directory: &Path,
    name: &str,
    explicit: bool,
) -> Result<(), String> {
    run_cli(&arguments(
        "validate-requirement-references",
        directory,
        name,
        explicit,
    ))?;
    Ok(())
}

fn assert_emit_refuses_overwrite(emit: &[String], path: &Path, bytes: &[u8]) -> Result<(), String> {
    let error = run_cli(emit).err().ok_or("CLI overwrote existing output")?;
    assert!(
        error.contains("create requirement reference catalog"),
        "{error}"
    );
    assert_eq!(bytes, fs::read(path).map_err(|error| error.to_string())?);
    Ok(())
}

fn assert_catalog_matches_fixture(fixture: &Fixture, bytes: &[u8]) -> Result<(), String> {
    let catalog: Catalog = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    assert_eq!(catalog.rows.len(), 145);
    assert_eq!(bytes, generation::canonical(&fixture.catalog)?);
    Ok(())
}
