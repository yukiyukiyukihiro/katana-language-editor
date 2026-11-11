use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::source_closure::generator::operational_fixture::fixture;
use crate::source_closure::operational_input::{EvidenceRef, SourceClosureInput};

#[path = "fixture/rewrite.rs"]
mod rewrite;

use rewrite::{rewrite_raw_paths, rewrite_value};

pub(super) struct StagingFixture {
    pub(super) root: PathBuf,
    pub(super) staging: PathBuf,
    pub(super) input: PathBuf,
}

pub(super) fn staging_fixture(name: &str) -> Result<StagingFixture, Box<dyn std::error::Error>> {
    let fixture = fixture(name)?;
    let staging = fixture.root.join("run-1");
    fs::create_dir_all(&staging)?;
    let input_value = staged_input(&fixture.input_json)?;
    stage_fixture_files(&fixture.input_json, &staging)?;
    write_profile_probes(&staging, &input_value.profile_probes)?;
    let input = write_assembled_input(&staging, &input_value)?;
    Ok(StagingFixture {
        root: fixture.root,
        staging,
        input,
    })
}

fn staged_input(fixture_input: &Path) -> Result<SourceClosureInput, Box<dyn std::error::Error>> {
    let mut value: serde_json::Value = serde_json::from_slice(&fs::read(fixture_input)?)?;
    rewrite_value(&mut value, "run-1");
    rewrite_raw_paths(&mut value);
    let mut input_value: SourceClosureInput = serde_json::from_value(value)?;
    refresh_staged_fingerprints(&mut input_value);
    Ok(input_value)
}

fn refresh_staged_fingerprints(input_value: &mut SourceClosureInput) {
    input_value
        .root
        .evidence
        .katana_external_ui
        .sort_by(|left, right| left.path.cmp(&right.path));
    input_value.root.katana_external_ui_fingerprint =
        EvidenceRef::set_fingerprint(&input_value.root.evidence.katana_external_ui);
    input_value.root.kle_tree_fingerprint =
        EvidenceRef::set_fingerprint(&input_value.root.evidence.kle_tree);
    input_value.root.kuc_tree_fingerprint =
        EvidenceRef::set_fingerprint(&input_value.root.evidence.kuc_tree);
    input_value.root.generator_fingerprint = EvidenceRef::set_fingerprint(&[
        input_value.root.evidence.generator_binary.clone(),
        input_value.root.evidence.generator_schema.clone(),
    ]);
    input_value.root.release_profile_matrix_fingerprint = input_value.matrix_fingerprint();
    for profile in &mut input_value.profile_probes {
        profile.fingerprint = profile.identity_fingerprint();
    }
    input_value.root.release_profile_matrix_fingerprint = input_value.matrix_fingerprint();
}

fn stage_fixture_files(fixture_input: &Path, staging: &Path) -> std::io::Result<()> {
    let fixture_parent = fixture_input
        .parent()
        .ok_or_else(|| io::Error::other("fixture input path has no parent"))?;
    fs::rename(fixture_parent.join("profiles"), staging.join("profiles"))?;
    let staging_provenance = staging.join("provenance");
    fs::rename(fixture_parent.join("raw/provenance"), &staging_provenance)?;
    let external_ui_lock = fixture_parent.join("provenance/external-ui/KatanA-Cargo.lock");
    let staged_external_ui_lock = staging_provenance.join("external-ui/KatanA-Cargo.lock");
    fs::create_dir(
        staged_external_ui_lock
            .parent()
            .ok_or_else(|| io::Error::other("external UI lock path has no parent"))?,
    )?;
    fs::rename(external_ui_lock, staged_external_ui_lock)?;
    Ok(())
}

fn write_profile_probes(
    staging: &Path,
    profiles: &[crate::source_closure::operational_input::ProfileProbeInput],
) -> Result<(), String> {
    for profile in profiles {
        let profile_dir = staging.join("profiles").join(&profile.id);
        crate::source_closure::operational_output::write_canonical_json(
            &profile_dir.join("probe.json"),
            profile,
        )?;
        let mut entries = profile_evidence(profile)
            .into_iter()
            .map(
                |evidence| crate::source_closure::operational_output::ChecksumEntry {
                    path: evidence.path,
                    sha256: evidence.sha256,
                },
            )
            .collect::<Vec<_>>();
        entries.sort_by(|left, right| left.path.cmp(&right.path));
        crate::source_closure::operational_output::write_canonical_json(
            &profile_dir.join("checksums.json"),
            &crate::source_closure::operational_output::ChecksumsFile {
                schema_version: "1".into(),
                profile_id: profile.id.clone(),
                entries,
            },
        )?;
    }
    Ok(())
}

fn write_assembled_input(
    staging: &Path,
    input_value: &SourceClosureInput,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let input = staging.join("assembled/source-closure-input.json");
    let input_parent = input
        .parent()
        .ok_or_else(|| io::Error::other("assembled input path has no parent"))?;
    fs::create_dir_all(input_parent)?;
    fs::write(&input, input_value.canonical_json_bytes()?)?;
    Ok(input)
}

fn profile_evidence(
    profile: &crate::source_closure::operational_input::ProfileProbeInput,
) -> Vec<crate::source_closure::operational_input::EvidenceRef> {
    let mut values = vec![
        profile.rustc_vv_raw.clone(),
        profile.rustc_cfg_raw.clone(),
        profile.cargo_resolution_raw.clone(),
        profile.cargo_lock_raw.clone(),
        profile.cfg_edge_probe.clone(),
    ];
    values.extend(profile.source_tree.clone());
    values
}

pub(super) fn unique_root(name: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| io::Error::other(format!("system clock is before Unix epoch: {error}")))?
        .as_nanos();
    Ok(std::env::temp_dir().join(format!(
        "kpc-source-closure-contract-{name}-{}-{}",
        std::process::id(),
        timestamp
    )))
}

pub(super) fn write_materialized_source_closure(
    staging: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let materialized = staging.join("materialized");
    fs::create_dir_all(&materialized)?;
    fs::write(materialized.join("source-closure.json"), b"source-closure")?;
    Ok(())
}

pub(super) fn alternative_seed_input(
    input: &SourceClosureInput,
) -> Result<SourceClosureInput, String> {
    let mut changed = input.clone();
    let member = input
        .root
        .evidence
        .katana_tree
        .iter()
        .find(|f| !input.katana_seed_paths.contains(&f.source_path))
        .ok_or("alternate source seed missing")?;
    changed.katana_seed_paths = vec![member.source_path.clone()];
    Ok(changed)
}
