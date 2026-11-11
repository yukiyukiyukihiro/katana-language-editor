use std::{fs, path::Path};

#[path = "operational_fixture_profile_commands.rs"]
mod commands;
use commands::capture_profile_command_evidence;

use super::super::operational_test_support::{TestResult, option_result};
use super::{DEFAULT_SEED_PATH, DEFAULT_TREE_PATHS};
use crate::source_closure::{
    fingerprint::sha256_hex,
    operational_input::{EvidenceRef, InactiveCfgEdge, ProfileProbeInput},
};

pub(super) fn make_profiles(
    input_dir: &Path,
    katana_root: &Path,
) -> TestResult<Vec<ProfileProbeInput>> {
    [
        ("macos-latest", "aarch64-apple-darwin"),
        ("windows-latest", "x86_64-pc-windows-msvc"),
        ("ubuntu-latest", "x86_64-unknown-linux-gnu"),
    ]
    .into_iter()
    .map(|(id, host)| make_profile(input_dir, id, host, katana_root))
    .collect()
}

struct ProfileCapture {
    vv: EvidenceRef,
    cfg: EvidenceRef,
    cargo: EvidenceRef,
    lock: EvidenceRef,
    source: Vec<EvidenceRef>,
    active: String,
    inactive: InactiveCfgEdge,
    probe: EvidenceRef,
}

fn make_profile(
    input_dir: &Path,
    id: &str,
    host: &str,
    katana_root: &Path,
) -> TestResult<ProfileProbeInput> {
    let capture = capture_profile_evidence(input_dir, id, host, katana_root)?;
    let mut profile = ProfileProbeInput {
        id: id.into(),
        runner_label: id.into(),
        katana_revision: crate::source_closure::operational_input::FIXED_KATANA_REVISION.into(),
        fingerprint: String::new(),
        rustc_host_triple: host.into(),
        rustc_vv_raw: profile_evidence(capture.vv, id, "rustc -vV"),
        rustc_cfg_raw: profile_evidence(capture.cfg, id, "rustc --print cfg"),
        cargo_resolution_raw: profile_evidence(
            capture.cargo,
            id,
            "cargo metadata --locked --offline --format-version 1",
        ),
        cargo_lock_raw: profile_evidence(capture.lock, id, "KatanA/Cargo.lock"),
        source_tree_fingerprint: EvidenceRef::set_fingerprint(&capture.source),
        source_tree: capture
            .source
            .into_iter()
            .map(|entry| profile_evidence(entry, id, "source tree capture"))
            .collect(),
        active_edge_ids: vec![capture.active],
        inactive_cfg_edges: vec![capture.inactive],
        cfg_edge_probe: profile_evidence(capture.probe, id, "cfg-edge-probe"),
    };
    profile.source_tree_fingerprint =
        EvidenceRef::profile_tree_fingerprint(id, &profile.source_tree);
    profile.fingerprint = profile.identity_fingerprint();
    Ok(profile)
}

fn capture_profile_evidence(
    input_dir: &Path,
    id: &str,
    host: &str,
    katana_root: &Path,
) -> TestResult<ProfileCapture> {
    let prefix = format!("profiles/{id}/raw");
    let (vv, cfg, cargo, lock) = capture_profile_command_evidence(input_dir, &prefix, id, host)?;
    let source = capture_profile_source_tree(input_dir, &prefix, katana_root)?;
    let (active, inactive) = profile_edges(id);
    let probe = write_profile_probe(input_dir, &prefix, &active, &inactive)?;
    Ok(ProfileCapture {
        vv,
        cfg,
        cargo,
        lock,
        source,
        active,
        inactive,
        probe,
    })
}

fn profile_edges(id: &str) -> (String, InactiveCfgEdge) {
    (
        format!("edge:{id}:active"),
        InactiveCfgEdge {
            edge_id: format!("edge:{id}:inactive"),
            predicate: format!("target_os = {id}"),
            span: format!("{DEFAULT_SEED_PATH}:1:1-{id}"),
        },
    )
}

fn write_profile_probe(
    input_dir: &Path,
    prefix: &str,
    active: &str,
    inactive: &InactiveCfgEdge,
) -> TestResult<EvidenceRef> {
    write_evidence(
        input_dir,
        &format!("{prefix}/cfg-edge-probe.txt"),
        format!(
            "{active}\n{}\n{}\n{}\n",
            inactive.edge_id, inactive.predicate, inactive.span
        )
        .as_bytes(),
    )
}

fn capture_profile_source_tree(
    input_dir: &Path,
    prefix: &str,
    katana_root: &Path,
) -> TestResult<Vec<EvidenceRef>> {
    DEFAULT_TREE_PATHS
        .iter()
        .map(|source_path| {
            let actual_path = katana_root.join(source_path);
            let source_bytes = fs::read(&actual_path).map_err(|error| {
                format!(
                    "actual source read failed for {}: {error}",
                    actual_path.display()
                )
            })?;
            write_evidence(
                input_dir,
                &format!("{prefix}/source-tree/{source_path}"),
                &source_bytes,
            )
        })
        .collect()
}

fn profile_evidence(mut evidence: EvidenceRef, runner: &str, command: &str) -> EvidenceRef {
    evidence.runner_label = runner.into();
    evidence.command_or_source = command.into();
    evidence
}

fn write_evidence(input_dir: &Path, relative: &str, bytes: &[u8]) -> TestResult<EvidenceRef> {
    let path = input_dir.join(relative);
    let parent = option_result(
        path.parent(),
        format!("evidence path has no parent: {}", path.display()),
    )?;
    fs::create_dir_all(parent)?;
    fs::write(&path, bytes)?;
    Ok(EvidenceRef {
        capture_id: format!("run::fixture::{relative}"),
        path: relative.into(),
        sha256: sha256_hex(bytes),
        command_or_source: "fixture-capture".into(),
        runner_label: "read-only-local-source".into(),
        exit_status: 0,
    })
}
