use std::path::Path;

use super::external_ui_dependency::{ARCHIVE_EVIDENCE_PATH, capture_locked_archive};
use super::fixed_reference::SdkSourceRoot;
use super::operational_input::{EvidenceRef, KatanaTreeEvidence};
use super::operational_output::capture_bytes;
use super::operational_process::{git_output, read_repo_file};

pub(super) fn capture_katana_tree(
    output_root: &Path,
    katana_root: &Path,
    source_paths: &[String],
    run_id: &str,
    evidence: &mut Vec<EvidenceRef>,
) -> Result<Vec<KatanaTreeEvidence>, String> {
    source_paths
        .iter()
        .map(|source_path| {
            let bytes = read_repo_file(katana_root, source_path)?;
            let raw_path = format!("provenance/katana/tree/{source_path}");
            let raw = capture_bytes(
                output_root,
                &raw_path,
                &bytes,
                run_id,
                "read-only-local-source",
                &format!("KatanA/{source_path}"),
                evidence,
            )?;
            Ok(KatanaTreeEvidence {
                source_path: source_path.clone(),
                evidence: raw,
            })
        })
        .collect()
}

pub(super) fn capture_external_ui(
    output_root: &Path,
    katana_root: &Path,
    run_id: &str,
    evidence: &mut Vec<EvidenceRef>,
) -> Result<Vec<EvidenceRef>, String> {
    let sdk = SdkSourceRoot::open(katana_root)?;
    let lock = sdk.read("Cargo.lock")?;
    let archive = capture_locked_archive(katana_root, &lock)?;
    let (symbols, symbol_command) = external_ui_symbols(katana_root)?;
    let lock_ref = capture_bytes(
        output_root,
        "provenance/external-ui/KatanA-Cargo.lock",
        &lock,
        run_id,
        "read-only-local-source",
        "KatanA/Cargo.lock",
        evidence,
    )?;
    let symbols_ref = capture_bytes(
        output_root,
        "provenance/external-ui/KatanA-ui-symbols.txt",
        &symbols,
        run_id,
        "read-only-local-source",
        &symbol_command,
        evidence,
    )?;
    let archive_ref = capture_external_ui_archive(output_root, &archive, run_id, evidence)?;
    Ok(vec![lock_ref, symbols_ref, archive_ref])
}

fn capture_external_ui_archive(
    output_root: &Path,
    archive: &[u8],
    run_id: &str,
    evidence: &mut Vec<EvidenceRef>,
) -> Result<EvidenceRef, String> {
    capture_bytes(
        output_root,
        ARCHIVE_EVIDENCE_PATH,
        archive,
        run_id,
        "read-only-local-source",
        "egui registry archive authenticated by fixed KatanA/Cargo.lock",
        evidence,
    )
}

fn external_ui_symbols(katana_root: &Path) -> Result<(Vec<u8>, String), String> {
    let args = [
        "grep",
        "-n",
        "-E",
        "TextEdit::multiline|TextEdit::load_state|TextEdit::store_state|Event::Paste|consume_shortcut",
        "--",
        "crates/katana-ui/src",
    ];
    let bytes = git_output(katana_root, &args)?;
    let command = format!("git -C {} {}", katana_root.display(), args.join(" "));
    Ok((bytes, command))
}
