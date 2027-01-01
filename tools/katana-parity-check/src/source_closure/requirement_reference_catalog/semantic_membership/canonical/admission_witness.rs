#[path = "admission_witness/evidence.rs"]
mod evidence;
#[path = "admission_witness/profiles.rs"]
mod profiles;
#[path = "admission_witness/root.rs"]
mod root;

use super::identity;
use crate::source_closure::{
    artifact_model::SourceClosureArtifact,
    fixed_reference::SdkSourceRoot,
    operational_input::SourceClosureInput,
    user_mandated_replace_route::{REVIEWED_TREE_SHA256, inventory_sha256},
};
use evidence::EvidenceCheck;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum CaptureWitnessEvidence {
    Captured { witness: Box<CaptureWitness> },
    NotCaptured { reason: String },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CaptureWitness {
    pub(super) input: SourceClosureInput,
    pub(super) input_identity_fingerprint: String,
    pub(super) root_identity_fingerprint: String,
    pub(super) profile_identity_fingerprints: Vec<String>,
    pub(super) run_id: String,
}

pub(super) fn capture(
    input: Option<&SourceClosureInput>,
    source: &SourceClosureArtifact,
    sdk: Option<&SdkSourceRoot>,
) -> Result<CaptureWitnessEvidence, String> {
    let Some(input) = input else {
        return Ok(CaptureWitnessEvidence::NotCaptured {
            reason: "verified_capture_input_unavailable".into(),
        });
    };
    let run_id = validate_input(input, source, sdk)?;
    Ok(CaptureWitnessEvidence::Captured {
        witness: Box::new(CaptureWitness {
            input: input.clone(),
            input_identity_fingerprint: input.identity_fingerprint(),
            root_identity_fingerprint: input.root.identity_fingerprint(),
            profile_identity_fingerprints: input
                .profile_probes
                .iter()
                .map(|p| p.identity_fingerprint())
                .collect(),
            run_id,
        }),
    })
}

pub(super) fn validate(
    witness: &CaptureWitnessEvidence,
    source: &SourceClosureArtifact,
    verified_input: Option<&SourceClosureInput>,
    sdk: Option<&SdkSourceRoot>,
) -> Result<(), String> {
    match witness {
        CaptureWitnessEvidence::NotCaptured { reason } => {
            if reason != "verified_capture_input_unavailable" || verified_input.is_some() {
                return Err("capture witness differs from available verified input".into());
            }
        }
        CaptureWitnessEvidence::Captured { witness: actual } => {
            let expected = capture(Some(&actual.input), source, sdk)?;
            identity::same("full ordered capture witness", &expected, witness)?;
            if let Some(input) = verified_input {
                identity::same("original verified capture input", input, &actual.input)?;
            }
        }
    }
    Ok(())
}

pub(super) fn reviewed_ui_inventory(witness: &CaptureWitnessEvidence) -> Option<String> {
    let CaptureWitnessEvidence::Captured { witness } = witness else {
        return None;
    };
    let hash = inventory_sha256(
        witness
            .input
            .root
            .evidence
            .katana_tree
            .iter()
            .map(|file| (file.source_path.as_str(), file.evidence.sha256.as_str())),
    );
    (hash == REVIEWED_TREE_SHA256).then_some(hash)
}

fn validate_input(
    input: &SourceClosureInput,
    source: &SourceClosureArtifact,
    sdk: Option<&SdkSourceRoot>,
) -> Result<String, String> {
    root::validate_header(input, source)?;
    let mut check = EvidenceCheck {
        ids: BTreeSet::new(),
        paths: BTreeSet::new(),
        run: None,
    };
    let root_files = root::validate_root(input, source, sdk, &mut check)?;
    profiles::validate_profiles(input, source, root_files, &mut check)?;
    check
        .run
        .ok_or_else(|| "capture witness run missing".into())
}
