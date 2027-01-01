use std::fs;
use std::path::Path;

use super::operational_test_support::{TestResult, string_result};
use crate::source_closure::{
    fingerprint::sha256_hex,
    operational_input::{EvidenceRef, KatanaTreeEvidence, SourceClosureInput},
    operational_loader::{SourceClosureInputLoaderVerifier, VerifiedSourceClosureInput},
};

pub(super) fn forge_captured_sources(
    input_json: &Path,
    checkout: &Path,
    forged_bytes: &[u8],
) -> TestResult<VerifiedSourceClosureInput> {
    forge_capture(input_json, checkout, None, forged_bytes)
}

pub(super) fn forge_captured_source(
    input_json: &Path,
    checkout: &Path,
    relative_path: &str,
    forged_bytes: &[u8],
) -> TestResult<VerifiedSourceClosureInput> {
    forge_capture(input_json, checkout, Some(relative_path), forged_bytes)
}

fn forge_capture(
    input_json: &Path,
    checkout: &Path,
    selected_path: Option<&str>,
    forged_bytes: &[u8],
) -> TestResult<VerifiedSourceClosureInput> {
    let mut input = string_result(SourceClosureInputLoaderVerifier::load(input_json))?
        .input()
        .clone();
    let evidence_root = input_json
        .parent()
        .ok_or("input JSON has no parent directory")?;

    forge_tree_capture(
        &mut input,
        evidence_root,
        checkout,
        selected_path,
        forged_bytes,
    )?;
    input.root.katana_tree_fingerprint =
        KatanaTreeEvidence::set_fingerprint(&input.root.evidence.katana_tree);
    forge_profile_captures(&mut input, evidence_root, selected_path, forged_bytes)?;
    input.root.release_profile_matrix_fingerprint = input.matrix_fingerprint();
    rewrite_input(input_json, &input)?;

    let verified = string_result(SourceClosureInputLoaderVerifier::load(input_json))?;
    Ok(verified)
}

fn forge_tree_capture(
    input: &mut SourceClosureInput,
    evidence_root: &Path,
    checkout: &Path,
    selected_path: Option<&str>,
    forged_bytes: &[u8],
) -> TestResult {
    let mut selected_root = false;
    for entry in &mut input.root.evidence.katana_tree {
        if selected_path.is_some_and(|path| path != entry.source_path) {
            continue;
        }
        selected_root = true;
        entry.evidence.sha256 = sha256_hex(forged_bytes);
        fs::write(evidence_root.join(&entry.evidence.path), forged_bytes)?;
        fs::write(checkout.join(&entry.source_path), forged_bytes)?;
    }
    if !selected_root {
        return Err(format!(
            "requested KatanA capture path does not exist: {}",
            selected_path.unwrap_or("<all>")
        )
        .into());
    }
    Ok(())
}

fn forge_profile_captures(
    input: &mut SourceClosureInput,
    evidence_root: &Path,
    selected_path: Option<&str>,
    forged_bytes: &[u8],
) -> TestResult {
    for profile in &mut input.profile_probes {
        forge_profile_capture(profile, evidence_root, selected_path, forged_bytes)?;
    }
    Ok(())
}

fn forge_profile_capture(
    profile: &mut crate::source_closure::operational_input::ProfileProbeInput,
    evidence_root: &Path,
    selected_path: Option<&str>,
    forged_bytes: &[u8],
) -> TestResult {
    let mut selected_profile = false;
    for evidence in &mut profile.source_tree {
        let expected_path = format!(
            "profiles/{}/raw/source-tree/{}",
            profile.id,
            selected_path.unwrap_or("")
        );
        if selected_path.is_some() && evidence.path != expected_path {
            continue;
        }
        selected_profile = true;
        evidence.sha256 = sha256_hex(forged_bytes);
        fs::write(evidence_root.join(&evidence.path), forged_bytes)?;
    }
    if !selected_profile {
        return Err(format!(
            "requested KatanA capture path has no raw evidence for profile {}: {}",
            profile.id,
            selected_path.unwrap_or("<all>")
        )
        .into());
    }
    profile.source_tree_fingerprint =
        EvidenceRef::profile_tree_fingerprint(&profile.id, &profile.source_tree);
    profile.fingerprint = profile.identity_fingerprint();
    Ok(())
}

pub(super) fn rewrite_input(input_json: &Path, input: &SourceClosureInput) -> TestResult {
    fs::write(input_json, string_result(input.canonical_json_bytes())?)?;
    Ok(())
}
