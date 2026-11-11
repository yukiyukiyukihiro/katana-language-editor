use std::{fs, path::Path};

use serde::{Deserialize, Serialize};

use crate::source_closure::{fingerprint::sha256_hex, operational_cli::CliOptions};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RegistryObservation {
    pub(super) mode: RegistryMode,
    pub(super) archive_sha256: Option<String>,
    pub(super) typed_identity_captured: bool,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum RegistryMode {
    NotRequested,
    ExplicitLocatorsUncaptured,
}

pub(super) fn check_options(options: &CliOptions, destination: &str) -> Result<(), String> {
    options.reject_unknown(&[
        "katana-repo",
        "source-closure",
        "anchor-catalog",
        "reference-catalog",
        "baseline-diagnostic",
        "registry-source",
        "registry-archive",
        destination,
    ])?;
    for name in [
        "katana-repo",
        "source-closure",
        "anchor-catalog",
        "reference-catalog",
        "baseline-diagnostic",
        destination,
    ] {
        absolute(options.one(name)?, name)?;
    }
    let source = options.values.contains_key("registry-source");
    let archive = options.values.contains_key("registry-archive");
    validate_registry_options(options, source, archive)
}

fn validate_registry_options(
    options: &CliOptions,
    source: bool,
    archive: bool,
) -> Result<(), String> {
    if source != archive {
        return Err("--registry-source and --registry-archive must be supplied together".into());
    }
    if source {
        for name in ["registry-source", "registry-archive"] {
            absolute(options.one(name)?, name)?;
        }
    }
    Ok(())
}

fn absolute(value: &str, name: &str) -> Result<(), String> {
    if !Path::new(value).is_absolute() {
        return Err(format!("--{name} requires an absolute local path"));
    }
    Ok(())
}

pub(super) fn registry(options: &CliOptions) -> Result<RegistryObservation, String> {
    if !options.values.contains_key("registry-source") {
        return Ok(RegistryObservation {
            mode: RegistryMode::NotRequested,
            archive_sha256: None,
            typed_identity_captured: false,
        });
    }
    let source = Path::new(options.one("registry-source")?);
    let archive = Path::new(options.one("registry-archive")?);
    if !source.is_dir() || !archive.is_file() {
        return Err("explicit registry locators require a directory and archive file".into());
    }
    let bytes = fs::read(archive).map_err(|error| format!("read registry archive: {error}"))?;
    /* WHY: 所在と実 bytes の観測は認証ではない。既存 private collector の代替にしない。 */
    Ok(RegistryObservation {
        mode: RegistryMode::ExplicitLocatorsUncaptured,
        archive_sha256: Some(sha256_hex(&bytes)),
        typed_identity_captured: false,
    })
}
