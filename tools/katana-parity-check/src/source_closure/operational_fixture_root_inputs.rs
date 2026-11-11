use std::{fs, path::Path};

use super::super::source_universe;
use crate::source_closure::{
    fixed_reference::SdkSourceRoot,
    operational_fixture_write::write_evidence,
    operational_input::{
        EvidenceRef, FIXED_KATANA_REVISION, KatanaTreeEvidence, ProfileProbeInput,
    },
    user_mandated_extensions::CANONICAL_USER_MANDATED_LEAVES,
};

pub(super) fn capture_user_and_source_evidence(
    input_dir: &Path,
) -> Result<(EvidenceRef, EvidenceRef, EvidenceRef), String> {
    let user = write_evidence(
        input_dir,
        "raw/provenance/user-mandated-leaves.json",
        CANONICAL_USER_MANDATED_LEAVES,
    )?;
    let source_universe = source_universe::capture(input_dir)?;
    let requirement_source_aliases = write_evidence(
        input_dir,
        "raw/provenance/editor-requirement-source-aliases.json",
        include_bytes!("../../../../docs/v0-1-0-editor-requirement-source-aliases.json"),
    )?;
    Ok((user, source_universe, requirement_source_aliases))
}

pub(super) fn capture_katana_tree_evidence(
    input_dir: &Path,
    katana_root: &Path,
    tree_paths: &[&str],
) -> Result<(EvidenceRef, Vec<KatanaTreeEvidence>), String> {
    let revision_bytes = format!("{FIXED_KATANA_REVISION}\n").into_bytes();
    let revision = write_evidence(
        input_dir,
        "raw/provenance/katana-revision.txt",
        &revision_bytes,
    )?;
    let katana_tree = tree_paths
        .iter()
        .map(|source_path| {
            let bytes = fs::read(katana_root.join(source_path)).map_err(|error| {
                format!(
                    "actual tree source read failed for {}: {error}",
                    katana_root.join(source_path).display()
                )
            })?;
            Ok(KatanaTreeEvidence {
                source_path: (*source_path).into(),
                evidence: write_evidence(
                    input_dir,
                    &format!("raw/provenance/katana-tree/{source_path}"),
                    &bytes,
                )?,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok((revision, katana_tree))
}

pub(super) fn capture_external_ui_evidence(
    input_dir: &Path,
    katana_root: &Path,
) -> Result<Vec<EvidenceRef>, String> {
    let external_ui_stub = write_evidence(
        input_dir,
        "raw/provenance/external-ui.txt",
        b"egui lock source symbol capture",
    )?;
    let external_ui_lock = SdkSourceRoot::open(katana_root)?.read("Cargo.lock")?;
    Ok(vec![
        write_evidence(
            input_dir,
            "provenance/external-ui/KatanA-Cargo.lock",
            &external_ui_lock,
        )?,
        external_ui_stub,
    ])
}

pub(super) fn capture_profile_matrix_evidence(
    input_dir: &Path,
    profiles: &[ProfileProbeInput],
) -> Result<Vec<EvidenceRef>, String> {
    profiles
        .iter()
        .map(|profile| {
            Ok(EvidenceRef {
                runner_label: profile.id.clone(),
                ..write_evidence(
                    input_dir,
                    &format!("raw/provenance/matrix-{}.json", profile.id),
                    profile.id.as_bytes(),
                )?
            })
        })
        .collect()
}

pub(super) fn capture_generator_evidence(
    input_dir: &Path,
) -> Result<(EvidenceRef, EvidenceRef), String> {
    let generator_binary = write_evidence(
        input_dir,
        "raw/provenance/generator.bin",
        b"generator binary bytes",
    )?;
    let generator_schema = write_evidence(
        input_dir,
        "raw/provenance/generator/schema.json",
        b"generator schema bytes",
    )?;
    Ok((generator_binary, generator_schema))
}
