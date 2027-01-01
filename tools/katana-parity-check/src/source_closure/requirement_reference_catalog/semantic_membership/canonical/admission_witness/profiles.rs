use super::super::identity;
use super::evidence::EvidenceCheck;
use crate::source_closure::{
    artifact_model::SourceClosureArtifact,
    operational_evidence::validate_rust_source_path,
    operational_input::{EvidenceRef, FIXED_KATANA_REVISION, SourceClosureInput},
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn validate_profiles(
    input: &SourceClosureInput,
    source: &SourceClosureArtifact,
    root_files: BTreeMap<&str, &str>,
    check: &mut EvidenceCheck,
) -> Result<(), String> {
    let root = &input.root;
    let count = crate::source_closure::root_model::CANONICAL_PROFILE_IDS.len();
    if input.profile_probes.len() != count
        || source.profiles.len() != count
        || root.evidence.release_profile_matrix.len() != count
    {
        return Err("capture witness requires complete three-profile matrix".into());
    }
    for (index, &expected) in crate::source_closure::root_model::CANONICAL_PROFILE_IDS
        .iter()
        .enumerate()
    {
        let probe = &input.profile_probes[index];
        check_profile(
            probe,
            expected,
            &input.root.evidence.release_profile_matrix[index],
            &source.profiles[index],
            &root_files,
            check,
        )?;
    }
    if input.matrix_fingerprint() != root.release_profile_matrix_fingerprint {
        return Err("capture witness release profile matrix fingerprint mismatch".into());
    }
    Ok(())
}

fn check_profile(
    probe: &crate::source_closure::operational_input::ProfileProbeInput,
    expected: &str,
    matrix_evidence: &EvidenceRef,
    source_profile: &crate::source_closure::profile_model::ProfileRecord,
    root_files: &BTreeMap<&str, &str>,
    check: &mut EvidenceCheck,
) -> Result<(), String> {
    if probe.id != expected
        || probe.runner_label != expected
        || probe.katana_revision != FIXED_KATANA_REVISION
        || probe.fingerprint != probe.identity_fingerprint()
    {
        return Err("capture witness profile identity/order mismatch".into());
    }
    check.record(matrix_evidence, expected)?;
    record_profile_evidence(probe, expected, check)?;
    validate_profile_commands(probe, expected)?;
    validate_profile_sources(probe, expected, root_files, check)?;
    validate_profile_edges(probe)?;
    validate_profile_projection(probe, source_profile)
}

fn record_profile_evidence(
    probe: &crate::source_closure::operational_input::ProfileProbeInput,
    expected: &str,
    check: &mut EvidenceCheck,
) -> Result<(), String> {
    for item in [
        &probe.rustc_vv_raw,
        &probe.rustc_cfg_raw,
        &probe.cargo_resolution_raw,
        &probe.cargo_lock_raw,
        &probe.cfg_edge_probe,
    ] {
        check.record(item, expected)?;
    }
    Ok(())
}

fn validate_profile_commands(
    probe: &crate::source_closure::operational_input::ProfileProbeInput,
    expected: &str,
) -> Result<(), String> {
    let host_ok = match expected {
        "macos-latest" => probe.rustc_host_triple.ends_with("-apple-darwin"),
        "windows-latest" => probe.rustc_host_triple.contains("-windows-"),
        "ubuntu-latest" => probe.rustc_host_triple.contains("-linux-"),
        _ => false,
    };
    if !host_ok
        || probe.rustc_vv_raw.command_or_source != "rustc -vV"
        || probe.rustc_cfg_raw.command_or_source != "rustc --print cfg"
        || !probe
            .cargo_resolution_raw
            .command_or_source
            .starts_with("cargo metadata --locked --offline --format-version 1")
        || !probe
            .cargo_lock_raw
            .command_or_source
            .ends_with("Cargo.lock")
    {
        return Err("capture witness profile command/host mismatch".into());
    }
    Ok(())
}

fn validate_profile_sources(
    probe: &crate::source_closure::operational_input::ProfileProbeInput,
    expected: &str,
    root_files: &BTreeMap<&str, &str>,
    check: &mut EvidenceCheck,
) -> Result<(), String> {
    if !probe.source_tree.windows(2).all(|p| p[0].path < p[1].path)
        || EvidenceRef::profile_tree_fingerprint(expected, &probe.source_tree)
            != probe.source_tree_fingerprint
    {
        return Err("capture witness profile source tree order or fingerprint mismatch".into());
    }
    let prefix = format!("profiles/{expected}/raw/source-tree/");
    let published_prefix = format!("evidence/{prefix}");
    let mut profile_files = BTreeMap::new();
    for item in &probe.source_tree {
        check.record(item, expected)?;
        let path = item
            .path
            .strip_prefix(&prefix)
            .or_else(|| item.path.strip_prefix(&published_prefix))
            .ok_or("capture witness profile tree path outside profile")?;
        validate_rust_source_path(path)?;
        if profile_files.insert(path, item.sha256.as_str()).is_some() {
            return Err("capture witness duplicate profile source".into());
        }
    }
    if profile_files != *root_files {
        return Err("capture witness profile tree differs from full root source set".into());
    }
    Ok(())
}

fn validate_profile_edges(
    probe: &crate::source_closure::operational_input::ProfileProbeInput,
) -> Result<(), String> {
    if probe.active_edge_ids.is_empty()
        || probe.inactive_cfg_edges.is_empty()
        || !probe.active_edge_ids.windows(2).all(|p| p[0] < p[1])
        || !probe
            .inactive_cfg_edges
            .windows(2)
            .all(|p| p[0].edge_id < p[1].edge_id)
    {
        return Err("capture witness active/inactive edges not complete and ordered".into());
    }
    let mut edges = BTreeSet::new();
    for id in &probe.active_edge_ids {
        if id.trim().is_empty() || !edges.insert(id.as_str()) {
            return Err("capture witness invalid active edge".into());
        }
    }
    for edge in &probe.inactive_cfg_edges {
        if edge.edge_id.trim().is_empty()
            || edge.predicate.trim().is_empty()
            || edge.span.trim().is_empty()
            || !edges.insert(edge.edge_id.as_str())
        {
            return Err("capture witness invalid inactive edge".into());
        }
    }
    Ok(())
}

fn validate_profile_projection(
    probe: &crate::source_closure::operational_input::ProfileProbeInput,
    source_profile: &crate::source_closure::profile_model::ProfileRecord,
) -> Result<(), String> {
    let record = crate::source_closure::profile_model::ProfileRecord {
        id: probe.id.clone(),
        runner_label: probe.runner_label.clone(),
        katana_revision: probe.katana_revision.clone(),
        fingerprint: probe.fingerprint.clone(),
        rustc_host_triple: probe.rustc_host_triple.clone(),
        rustc_cfg_sha256: probe.rustc_cfg_raw.sha256.clone(),
        cargo_resolution_sha256: probe.cargo_resolution_raw.sha256.clone(),
        lockfile_sha256: probe.cargo_lock_raw.sha256.clone(),
        active_edge_ids: probe.active_edge_ids.clone(),
        inactive_cfg_edges: probe.inactive_cfg_edges.clone(),
    };
    identity::same("witness source profile projection", &record, source_profile)
}
