use super::artifact_model::SourceDerivedNativeTargetRecord;
use super::fingerprint::sha256_hex;
use super::fixed_locale_sources;
use super::fixed_reference::SdkSourceRoot;
use super::operational_input::FIXED_KATANA_REVISION;
use super::root_model::ManifestRoot;
use serde_json::Value;
use std::{collections::BTreeSet, path::Path};

pub(super) const GENERATED_BY: &str = "katana-source-closure-generator";
pub(super) const TARGET_SOURCE_PATH: &str = "crates/katana-ui/src/views/panels/explorer/empty.rs";
const TARGET_SOURCE_START_LINE: usize = 52;
const TARGET_SOURCE_END_LINE: usize = 60;
const TARGET_SOURCE_SPAN: &str = "katana:crates/katana-ui/src/views/panels/explorer/empty.rs:52-60";
type LocaleSourceInput = (String, Vec<u8>);

pub(super) fn generate(
    root: &ManifestRoot,
    katana_root: &Path,
) -> Result<SourceDerivedNativeTargetRecord, String> {
    let sdk = SdkSourceRoot::open(katana_root)?;
    let source = sdk.read(TARGET_SOURCE_PATH)?;
    generate_from_bytes(root, &source, &fixed_locale_sources::read(&sdk)?)
}

fn generate_from_bytes(
    root: &ManifestRoot,
    source: &[u8],
    locales: &[LocaleSourceInput],
) -> Result<SourceDerivedNativeTargetRecord, String> {
    validate_fixed_revision(root)?;
    validate_target_source(source)?;
    Ok(SourceDerivedNativeTargetRecord {
        schema_version: "1".into(),
        generated_by: GENERATED_BY.into(),
        katana_revision: root.katana_revision.clone(),
        profile_fingerprint: root.release_profile_matrix_fingerprint.clone(),
        source_span_digest: sha256_hex(TARGET_SOURCE_SPAN.as_bytes()),
        role_digest: sha256_hex(b"AXButton"),
        name_digests: locale_name_digests(locales)?.into_iter().collect(),
    })
}

fn validate_fixed_revision(root: &ManifestRoot) -> Result<(), String> {
    (root.katana_revision == FIXED_KATANA_REVISION)
        .then_some(())
        .ok_or_else(|| "native target source must use the fixed KatanA revision".into())
}

fn validate_target_source(source: &[u8]) -> Result<(), String> {
    let text = std::str::from_utf8(source)
        .map_err(|error| format!("native target source is not UTF-8: {error}"))?;
    let selected = text
        .lines()
        .collect::<Vec<_>>()
        .get(TARGET_SOURCE_START_LINE - 1..TARGET_SOURCE_END_LINE)
        .ok_or_else(|| "native target source span is outside the fixed source".to_string())?
        .join("\n");
    [
        "egui::Button::new",
        "I18nOps::get().menu.open_workspace",
        "pick_open_workspace",
    ]
    .iter()
    .all(|marker| selected.contains(marker))
    .then_some(())
    .ok_or_else(|| "fixed empty Explorer Open Workspace source span changed".into())
}

fn locale_name_digests(locales: &[LocaleSourceInput]) -> Result<BTreeSet<String>, String> {
    if locales.is_empty() {
        return Err("fixed KatanA locale directory contains no locale JSON files".into());
    }
    locales
        .iter()
        .map(|(name, bytes)| locale_name_digest(name, bytes))
        .collect()
}

fn locale_name_digest(name: &str, bytes: &[u8]) -> Result<String, String> {
    let locale: Value = serde_json::from_slice(bytes)
        .map_err(|error| format!("fixed locale {name} is invalid JSON: {error}"))?;
    let label = locale
        .get("menu")
        .and_then(|menu| menu.get("open_workspace"))
        .and_then(Value::as_str)
        .filter(|label| !label.is_empty())
        .ok_or_else(|| format!("fixed locale {name} has no non-empty menu.open_workspace label"))?;
    Ok(sha256_hex(label.as_bytes()))
}

#[cfg(test)]
#[path = "native_target/tests.rs"]
mod tests;
