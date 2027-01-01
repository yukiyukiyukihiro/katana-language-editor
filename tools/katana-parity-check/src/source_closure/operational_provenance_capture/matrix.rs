use std::fs;

use super::super::operational_cli::{PROFILE_IDS, PROFILE_SOURCE_PREFIX};
use super::super::operational_input::{EvidenceRef, ProfileProbeInput};
use super::super::operational_input_assembly::load_profile_probes;
use super::super::operational_output::capture_bytes;
use super::{MatrixProvenanceEvidence, ProvenanceCapturePaths};

pub(super) fn capture_matrix_evidence(
    paths: &ProvenanceCapturePaths,
    evidence: &mut Vec<EvidenceRef>,
) -> Result<MatrixProvenanceEvidence, String> {
    let probes = load_profile_probes(&paths.output_root)?;
    super::super::operational_input_assembly::verify_profile_revisions_for_capture(&probes)?;
    let evidence = capture_matrix_probe_evidence(paths, &probes, evidence)?;
    Ok(MatrixProvenanceEvidence { probes, evidence })
}

fn capture_matrix_probe_evidence(
    paths: &ProvenanceCapturePaths,
    probes: &[ProfileProbeInput],
    evidence: &mut Vec<EvidenceRef>,
) -> Result<Vec<EvidenceRef>, String> {
    let mut matrix_evidence = Vec::new();
    for (id, probe) in PROFILE_IDS.iter().zip(probes) {
        let probe_path = paths
            .output_root
            .join(PROFILE_SOURCE_PREFIX)
            .join(id)
            .join("probe.json");
        let bytes = fs::read(&probe_path)
            .map_err(|error| format!("failed to read profile probe {id}: {error}"))?;
        let matrix_ref = capture_bytes(
            &paths.stage_root,
            &format!("provenance/matrix/{id}.json"),
            &bytes,
            &paths.run_id,
            id,
            &format!("profiles/{id}/probe.json"),
            evidence,
        )?;
        if probe.id != *id {
            return Err(format!("profile probe id mismatch while assembling {id}"));
        }
        matrix_evidence.push(matrix_ref);
    }
    Ok(matrix_evidence)
}
