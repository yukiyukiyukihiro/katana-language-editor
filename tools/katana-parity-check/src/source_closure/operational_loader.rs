use std::path::Path;

use super::external_ui_dependency::is_archive_evidence_path;
use super::operational_input::SourceClosureInput;
use super::operational_validation::InputVerifier;

pub struct SourceClosureInputLoaderVerifier;

pub struct VerifiedSourceClosureInput {
    pub(super) input: SourceClosureInput,
    pub(super) identity_fingerprint: String,
    pub(super) external_ui_archive: Option<Vec<u8>>,
}

impl SourceClosureInputLoaderVerifier {
    pub fn load(input_json: &Path) -> Result<VerifiedSourceClosureInput, String> {
        let input_json = input_json
            .canonicalize()
            .map_err(|error| format!("input JSON is missing or unreadable: {error}"))?;
        let input_parent = input_json
            .parent()
            .ok_or_else(|| "input JSON has no parent directory".to_string())?;
        let evidence_dir =
            if input_parent.file_name().and_then(|name| name.to_str()) == Some("assembled") {
                input_parent
                    .parent()
                    .ok_or_else(|| "assembled input has no staging root".to_string())?
                    .to_path_buf()
            } else {
                input_parent.to_path_buf()
            };
        let bytes = std::fs::read(&input_json)
            .map_err(|error| format!("failed to read input JSON: {error}"))?;
        let input: SourceClosureInput = serde_json::from_slice(&bytes)
            .map_err(|error| format!("invalid SourceClosureInput JSON: {error}"))?;
        if bytes != input.canonical_json_bytes()? {
            return Err("SourceClosureInput JSON is not canonical".into());
        }
        InputVerifier::new(&evidence_dir, &input_json).verify(&input)?;
        let external_ui_archive = read_external_ui_archive(&input, &evidence_dir, &input_json)?;
        Ok(VerifiedSourceClosureInput {
            identity_fingerprint: input.identity_fingerprint(),
            external_ui_archive,
            input,
        })
    }
}

fn read_external_ui_archive(
    input: &SourceClosureInput,
    evidence_dir: &Path,
    input_json: &Path,
) -> Result<Option<Vec<u8>>, String> {
    let mut entries = input
        .root
        .evidence
        .katana_external_ui
        .iter()
        .filter(|entry| is_archive_evidence_path(&entry.path));
    let Some(entry) = entries.next() else {
        return Ok(None);
    };
    if entries.next().is_some() {
        return Err("duplicate captured egui registry archive".into());
    }
    InputVerifier::new(evidence_dir, input_json)
        .read_evidence(entry, "read-only-local-source")
        .map(Some)
}

impl VerifiedSourceClosureInput {
    pub fn identity_fingerprint(&self) -> &str {
        &self.identity_fingerprint
    }

    pub(crate) fn input(&self) -> &SourceClosureInput {
        &self.input
    }
}
