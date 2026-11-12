use std::path::Path;

use super::external_ui_dependency::{
    ARCHIVE_EVIDENCE_PATH, EPAINT_ARCHIVE_EVIDENCE_PATH, EPAINT_CURSOR_EVIDENCE_PATH,
    capture_epaint_cursor_proof, capture_locked_archive, capture_locked_epaint_archive,
};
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
    let files = external_ui_files(katana_root, &lock)?;
    let mut refs = capture_external_ui_metadata(output_root, katana_root, &lock, run_id, evidence)?;
    for (path, command, bytes) in files {
        refs.push(capture_bytes(
            output_root,
            path,
            &bytes,
            run_id,
            "read-only-local-source",
            command,
            evidence,
        )?);
    }
    Ok(refs)
}

type ExternalUiFile = (&'static str, &'static str, Vec<u8>);
const EXTERNAL_UI_FILE_COUNT: usize = 3;

fn external_ui_files(
    katana_root: &Path,
    lock: &[u8],
) -> Result<[ExternalUiFile; EXTERNAL_UI_FILE_COUNT], String> {
    let egui = capture_locked_archive(katana_root, lock)?;
    let epaint = capture_locked_epaint_archive(katana_root, lock)?;
    let proof = capture_epaint_cursor_proof(lock, &epaint)?;
    Ok([
        (
            ARCHIVE_EVIDENCE_PATH,
            "egui registry archive authenticated by fixed KatanA/Cargo.lock",
            egui,
        ),
        (
            EPAINT_ARCHIVE_EVIDENCE_PATH,
            "epaint registry archive authenticated by fixed KatanA/Cargo.lock",
            epaint,
        ),
        (
            EPAINT_CURSOR_EVIDENCE_PATH,
            "fixed epaint source spans authenticated by the registry archive",
            proof,
        ),
    ])
}

fn capture_external_ui_metadata(
    output_root: &Path,
    katana_root: &Path,
    lock: &[u8],
    run_id: &str,
    evidence: &mut Vec<EvidenceRef>,
) -> Result<Vec<EvidenceRef>, String> {
    let (symbols, symbol_command) = external_ui_symbols(katana_root)?;
    let lock_ref = capture_bytes(
        output_root,
        "provenance/external-ui/KatanA-Cargo.lock",
        lock,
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
    Ok(vec![lock_ref, symbols_ref])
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
