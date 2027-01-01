use std::path::Path;

use super::{TestResult, write_evidence};
use crate::source_closure::operational_input::EvidenceRef;

type CommandEvidence = (EvidenceRef, EvidenceRef, EvidenceRef, EvidenceRef);

pub(super) fn capture_profile_command_evidence(
    input_dir: &Path,
    prefix: &str,
    id: &str,
    host: &str,
) -> TestResult<CommandEvidence> {
    let vv = write_evidence(
        input_dir,
        &format!("{prefix}/rustc-vv.txt"),
        format!("rustc 1.85.0\nhost: {host}\n").as_bytes(),
    )?;
    let cfg = write_evidence(
        input_dir,
        &format!("{prefix}/rustc-cfg.txt"),
        format!("target_os=\"{}\"\nfeature=editor\n", target_os(id)).as_bytes(),
    )?;
    let cargo = write_evidence(
        input_dir,
        &format!("{prefix}/cargo-resolution.json"),
        format!("{{\"profile\":\"{id}\",\"locked\":true}}").as_bytes(),
    )?;
    let lock = write_evidence(
        input_dir,
        &format!("{prefix}/Cargo.lock"),
        format!("# lock for {id}\n").as_bytes(),
    )?;
    Ok((vv, cfg, cargo, lock))
}

fn target_os(id: &str) -> &'static str {
    match id {
        "macos-latest" => "macos",
        "windows-latest" => "windows",
        "ubuntu-latest" => "linux",
        _ => "unknown",
    }
}
