use super::admission_witness::CaptureWitnessEvidence;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ReviewedRange {
    pub(super) role: String,
    pub(super) path: String,
    pub(super) file_sha256: String,
    pub(super) first_line: usize,
    pub(super) last_line: usize,
    pub(super) excerpt_sha256: String,
}

pub(super) struct RangePin {
    pub(super) role: &'static str,
    pub(super) path: &'static str,
    pub(super) file_sha256: &'static str,
    pub(super) first_line: usize,
    pub(super) last_line: usize,
    pub(super) excerpt_sha256: &'static str,
}

pub(super) fn capture(witness: &CaptureWitnessEvidence, pins: &[RangePin]) -> Vec<ReviewedRange> {
    let CaptureWitnessEvidence::Captured { witness } = witness else {
        return Vec::new();
    };
    let tree = &witness.input.root.evidence.katana_tree;
    if !pins.iter().all(|pin| {
        tree.iter()
            .any(|file| file.source_path == pin.path && file.evidence.sha256 == pin.file_sha256)
    }) {
        return Vec::new();
    }
    pins.iter().map(ReviewedRange::from).collect()
}

impl From<&RangePin> for ReviewedRange {
    fn from(pin: &RangePin) -> Self {
        Self {
            role: pin.role.into(),
            path: pin.path.into(),
            file_sha256: pin.file_sha256.into(),
            first_line: pin.first_line,
            last_line: pin.last_line,
            excerpt_sha256: pin.excerpt_sha256.into(),
        }
    }
}

#[cfg(test)]
pub(super) fn verify_fixed_ranges(pins: &[RangePin]) -> Result<(), String> {
    use crate::source_closure::{fingerprint::sha256_hex, fixed_reference::SdkSourceRoot};
    let root = crate::source_closure::fixed_reference::fixed_reference_root()?;
    let sdk = SdkSourceRoot::open(root)?;
    for pin in pins {
        let source = String::from_utf8(sdk.read(pin.path)?).map_err(|error| error.to_string())?;
        assert_eq!(sha256_hex(source.as_bytes()), pin.file_sha256);
        let excerpt = source
            .split_inclusive('\n')
            .skip(pin.first_line - 1)
            .take(pin.last_line - pin.first_line + 1)
            .collect::<String>();
        assert_eq!(
            sha256_hex(excerpt.as_bytes()),
            pin.excerpt_sha256,
            "{}",
            pin.role
        );
    }
    Ok(())
}
