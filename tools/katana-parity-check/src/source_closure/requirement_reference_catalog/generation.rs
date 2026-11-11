use std::{fs, io::Write, path::Path};

use super::{
    model::{Catalog, RULE_REVISION, SCHEMA},
    row_selection, sources,
};
use crate::source_closure::{
    artifact_model::SourceClosureArtifact,
    fingerprint::sha256_hex,
    fixed_reference::SdkSourceRoot,
    operational_cli::CliOptions,
    operational_input::FIXED_KATANA_REVISION,
    source_anchor::{model::SourceAnchorCatalog, validation::CatalogValidator},
    source_requirement_alias_ledger::{ALIAS_LEDGER, REQUIREMENTS, RequirementSourceAliasLedger},
};

type CatalogInputs = (SourceClosureArtifact, Vec<u8>, SourceAnchorCatalog, Vec<u8>);

pub(super) fn sdk(options: &CliOptions) -> Result<SdkSourceRoot, String> {
    match options.values.get("katana-repo") {
        Some(_) => SdkSourceRoot::open(Path::new(options.one("katana-repo")?)),
        None => SdkSourceRoot::open_default(),
    }
}

pub(super) fn canonical<T: serde::Serialize>(value: &T) -> Result<Vec<u8>, String> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    Ok(bytes)
}

pub(super) fn emit(options: &CliOptions) -> Result<(), String> {
    let output = Path::new(options.one("output")?);
    let sdk = sdk(options)?;
    let (closure, closure_bytes, anchors, anchor_bytes) = inputs(options)?;
    let catalog = build(&closure, &closure_bytes, &anchor_bytes, &anchors, &sdk)?;
    write_exclusive(output, &canonical(&catalog)?)
}

pub(super) fn inputs(options: &CliOptions) -> Result<CatalogInputs, String> {
    let closure_bytes = fs::read(options.one("source-closure")?)
        .map_err(|error| format!("read canonical source closure: {error}"))?;
    let closure = serde_json::from_slice(&closure_bytes)
        .map_err(|error| format!("invalid source closure: {error}"))?;
    let anchor_bytes = fs::read(options.one("anchor-catalog")?)
        .map_err(|error| format!("read source anchor catalog: {error}"))?;
    let anchors = serde_json::from_slice(&anchor_bytes)
        .map_err(|error| format!("invalid source anchor catalog: {error}"))?;
    Ok((closure, closure_bytes, anchors, anchor_bytes))
}

pub(super) fn build(
    closure: &SourceClosureArtifact,
    closure_bytes: &[u8],
    anchor_bytes: &[u8],
    anchors: &SourceAnchorCatalog,
    sdk: &SdkSourceRoot,
) -> Result<Catalog, String> {
    verify_canonical_anchors(anchors, anchor_bytes)?;
    CatalogValidator::validate_sdk_authenticated(anchors, closure, closure_bytes, sdk)?;
    row_selection::directory_set::verify_sdk(sdk)?;
    let aliases = RequirementSourceAliasLedger::verified_alias_entries()?;
    let sources = sources::load(closure, sdk)?;
    let rows = row_selection::collect(&aliases, &sources)?;
    let lock = sdk.read("Cargo.lock")?;
    std::str::from_utf8(&lock).map_err(|error| format!("SDK Cargo.lock is not UTF-8: {error}"))?;
    Ok(Catalog {
        schema: SCHEMA.into(),
        rule_revision: RULE_REVISION.into(),
        diagnostic_only: true,
        execution: false,
        passing: false,
        source_closure_sha256: sha256_hex(closure_bytes),
        source_anchor_sha256: sha256_hex(anchor_bytes),
        requirements_sha256: sha256_hex(REQUIREMENTS.as_bytes()),
        katana_revision: FIXED_KATANA_REVISION.into(),
        root: closure.root.clone(),
        alias_ledger_sha256: sha256_hex(ALIAS_LEDGER.as_bytes()),
        cargo_lock_sha256: sha256_hex(&lock),
        rows,
    })
}

fn verify_canonical_anchors(
    anchors: &SourceAnchorCatalog,
    anchor_bytes: &[u8],
) -> Result<(), String> {
    if canonical(anchors)? != anchor_bytes {
        return Err("source anchor catalog is not canonical JSON".into());
    }
    Ok(())
}

pub(super) fn write_exclusive(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| format!("create requirement reference catalog: {error}"))?;
    file.write_all(bytes)
        .map_err(|error| format!("write requirement reference catalog: {error}"))
}
