use super::*;
use crate::source_closure::operational_input::{
    EvidenceRef, KatanaTreeEvidence, SourceClosureInput,
};

pub(in crate::source_closure) fn verify_capture_mutations(
    input: &SourceClosureInput,
    source: &SourceClosureArtifact,
    sdk: &SdkSourceRoot,
) -> Result<(), String> {
    let witness = super::super::admission_witness::capture(Some(input), source, Some(sdk))?;
    super::super::admission_witness::validate(&witness, source, Some(input), Some(sdk))?;
    super::super::admission_witness::validate(&witness, source, None, None)?;
    for root_tree in [false, true] {
        for mutation in ["missing", "duplicate", "reorder"] {
            let mut changed = input.clone();
            if root_tree {
                let values = &mut changed.root.evidence.katana_tree;
                assert!(values.len() >= 2);
                match mutation {
                    "missing" => {
                        values.pop();
                    }
                    "duplicate" => values.push(values[0].clone()),
                    _ => values.swap(0, 1),
                }
            } else {
                let values = &mut changed.profile_probes[0].source_tree;
                assert!(values.len() >= 2);
                match mutation {
                    "missing" => {
                        values.pop();
                    }
                    "duplicate" => values.push(values[0].clone()),
                    _ => values.swap(0, 1),
                }
            }
            recompute(&mut changed);
            let mut parent = source.clone();
            rebind_parent(&mut parent, &changed);
            let expected = match (root_tree, mutation) {
                (true, "missing") => format!(
                    "capture witness closure source missing or mismatched: {}",
                    input
                        .root
                        .evidence
                        .katana_tree
                        .last()
                        .ok_or("root member missing")?
                        .source_path
                ),
                (true, _) => "capture witness root tree order or fingerprint mismatch".into(),
                (false, "missing") => {
                    "capture witness profile tree differs from full root source set".into()
                }
                (false, _) => {
                    "capture witness profile source tree order or fingerprint mismatch".into()
                }
            };
            assert_rejection(&witness, changed, &parent, &expected)?;
        }
    }
    for mutation in ["missing", "duplicate", "reorder"] {
        let mut changed = input.clone();
        match mutation {
            "missing" => {
                changed.profile_probes.pop();
            }
            "duplicate" => changed
                .profile_probes
                .push(changed.profile_probes[0].clone()),
            _ => changed.profile_probes.swap(0, 1),
        }
        recompute(&mut changed);
        let mut parent = source.clone();
        rebind_parent(&mut parent, &changed);
        let reason = if mutation == "reorder" {
            "capture witness profile identity/order mismatch"
        } else {
            "capture witness requires complete three-profile matrix"
        };
        assert_rejection(&witness, changed, &parent, reason)?;
    }
    let mut changed = input.clone();
    changed.profile_probes[0].rustc_cfg_raw.capture_id = "run::other::cfg".into();
    recompute(&mut changed);
    let mut parent = source.clone();
    rebind_parent(&mut parent, &changed);
    assert_rejection(
        &witness,
        changed,
        &parent,
        "capture witness mixes capture runs",
    )?;

    let mut changed = input.clone();
    changed.root.generated_at_utc = "2026-08-22T00:00:00Z".into();
    assert_ne!(changed.root.generated_at_utc, input.root.generated_at_utc);
    recompute(&mut changed);
    assert_rejection(
        &witness,
        changed,
        source,
        "witness/source root differs from independent semantic reconstruction",
    )?;

    let mut changed = input.clone();
    changed.profile_probes[0].rustc_cfg_raw.sha256 =
        crate::source_closure::fingerprint::sha256_hex(b"different cfg bytes");
    recompute(&mut changed);
    let mut parent = source.clone();
    parent.root = changed.root.to_manifest_root();
    assert_rejection(
        &witness,
        changed,
        &parent,
        "witness source profile projection differs from independent semantic reconstruction",
    )?;

    let mut noncore = input.clone();
    let item = noncore
        .root
        .evidence
        .katana_tree
        .iter_mut()
        .find(|f| !super::super::workspace_admission::CORE.contains(&f.source_path.as_str()))
        .ok_or("noncore source required")?;
    let path = item.source_path.clone();
    let hash = crate::source_closure::fingerprint::sha256_hex(b"noncore SDK mismatch");
    item.evidence.sha256 = hash.clone();
    noncore.root.katana_tree_fingerprint =
        KatanaTreeEvidence::set_fingerprint(&noncore.root.evidence.katana_tree);
    for probe in &mut noncore.profile_probes {
        let suffix = format!("source-tree/{path}");
        let entry = probe
            .source_tree
            .iter_mut()
            .find(|e| e.path.ends_with(&suffix))
            .ok_or("profile noncore source missing")?;
        entry.sha256 = hash.clone();
        probe.source_tree_fingerprint =
            EvidenceRef::profile_tree_fingerprint(&probe.id, &probe.source_tree);
        probe.fingerprint = probe.identity_fingerprint();
    }
    noncore.root.release_profile_matrix_fingerprint = noncore.matrix_fingerprint();
    let mut tampered_source = source.clone();
    tampered_source.root = noncore.root.to_manifest_root();
    for file in &mut tampered_source.files {
        if file.path == path {
            file.sha256 = hash.clone();
        }
    }
    for (record, probe) in tampered_source
        .profiles
        .iter_mut()
        .zip(&noncore.profile_probes)
    {
        record.fingerprint = probe.fingerprint.clone();
    }
    let embedded =
        super::super::admission_witness::capture(Some(&noncore), &tampered_source, None)?;
    super::super::admission_witness::validate(&embedded, &tampered_source, Some(&noncore), None)?;
    assert!(matches!(
        super::super::admission_witness::validate(&embedded, &tampered_source, None, Some(sdk)),
        Err(error) if error == format!("capture witness SDK root source differs: {path}")
    ));
    Ok(())
}

fn recompute(input: &mut SourceClosureInput) {
    input.root.katana_tree_fingerprint =
        KatanaTreeEvidence::set_fingerprint(&input.root.evidence.katana_tree);
    for probe in &mut input.profile_probes {
        probe.source_tree_fingerprint =
            EvidenceRef::profile_tree_fingerprint(&probe.id, &probe.source_tree);
        probe.fingerprint = probe.identity_fingerprint();
    }
    input.root.release_profile_matrix_fingerprint = input.matrix_fingerprint();
}

fn rebind_parent(source: &mut SourceClosureArtifact, input: &SourceClosureInput) {
    source.root = input.root.to_manifest_root();
    source.profiles = input
        .profile_probes
        .iter()
        .map(|probe| ProfileRecord {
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
        })
        .collect();
}

fn reseal(
    original: &super::super::admission_witness::CaptureWitnessEvidence,
    input: SourceClosureInput,
) -> Result<super::super::admission_witness::CaptureWitnessEvidence, String> {
    let mut changed = original.clone();
    let super::super::admission_witness::CaptureWitnessEvidence::Captured { witness } =
        &mut changed
    else {
        return Err("positive capture required".into());
    };
    witness.input_identity_fingerprint = input.identity_fingerprint();
    witness.root_identity_fingerprint = input.root.identity_fingerprint();
    witness.profile_identity_fingerprints = input
        .profile_probes
        .iter()
        .map(|p| p.identity_fingerprint())
        .collect();
    witness.input = input;
    Ok(changed)
}

fn assert_rejection(
    original: &super::super::admission_witness::CaptureWitnessEvidence,
    input: SourceClosureInput,
    source: &SourceClosureArtifact,
    reason: &str,
) -> Result<(), String> {
    let changed = reseal(original, input)?;
    let super::super::admission_witness::CaptureWitnessEvidence::Captured { witness } = &changed
    else {
        return Err("captured test witness missing".into());
    };
    assert_eq!(
        witness.input_identity_fingerprint,
        witness.input.identity_fingerprint()
    );
    assert_eq!(
        witness.root_identity_fingerprint,
        witness.input.root.identity_fingerprint()
    );
    assert_eq!(
        witness.profile_identity_fingerprints,
        witness
            .input
            .profile_probes
            .iter()
            .map(|p| p.identity_fingerprint())
            .collect::<Vec<_>>()
    );
    /* WHY: 元inputとのexact比較を外し、自己fingerprintと親投影を更新した変異の固有検査を分離する。 */
    assert!(matches!(
        super::super::admission_witness::validate(&changed, source, None, None),
        Err(error) if error == reason
    ));
    Ok(())
}

#[test]
fn sdk_full_root_rejects_root_only_noncore_even_when_embedded_witness_passes() -> Result<(), String>
{
    let fixture = crate::source_closure::generator::operational_fixture("root-only-noncore")
        .map_err(|e| e.to_string())?;
    let verified =
        crate::source_closure::operational_loader::SourceClosureInputLoaderVerifier::load(
            &fixture.input_json,
        )?;
    let prepared = crate::source_closure::materializer::SourceClosureMaterializer::materialize_partial_fixture(
        &verified, &fixture.katana_root, &fixture.root.join("not-published"),
    )?;
    let sdk = SdkSourceRoot::open(&fixture.katana_root)?;
    let mut input = verified.input().clone();
    let mut source = prepared.source;
    let path = "crates/katana-ui/src/shell_ui/shell_ui_frame/main_panels.rs";
    assert!(!super::super::workspace_admission::CORE.contains(&path));
    assert!(!source.files.iter().any(|f| f.path == path));
    assert!(
        !input
            .root
            .evidence
            .katana_tree
            .iter()
            .any(|f| f.source_path == path)
    );
    let bytes = sdk.read(path)?;
    let hash = crate::source_closure::fingerprint::sha256_hex(&bytes);
    let mut root_member = input
        .root
        .evidence
        .katana_tree
        .first()
        .ok_or("root member missing")?
        .clone();
    root_member.source_path = path.into();
    root_member.evidence.path = format!("raw/provenance/katana-tree/{path}");
    root_member.evidence.capture_id = format!("run::fixture::root-only::{path}");
    root_member.evidence.sha256 = hash.clone();
    input.root.evidence.katana_tree.push(root_member);
    input
        .root
        .evidence
        .katana_tree
        .sort_by(|a, b| a.source_path.cmp(&b.source_path));
    for probe in &mut input.profile_probes {
        let mut entry = probe
            .source_tree
            .first()
            .ok_or("profile member missing")?
            .clone();
        entry.path = format!("profiles/{}/raw/source-tree/{path}", probe.id);
        entry.capture_id = format!("run::fixture::root-only::{}::{path}", probe.id);
        entry.sha256 = hash.clone();
        probe.source_tree.push(entry);
        probe.source_tree.sort_by(|a, b| a.path.cmp(&b.path));
    }
    recompute(&mut input);
    rebind_parent(&mut source, &input);
    let positive = super::super::admission_witness::capture(Some(&input), &source, Some(&sdk))?;
    super::super::admission_witness::validate(&positive, &source, Some(&input), Some(&sdk))?;
    let mismatch = crate::source_closure::fingerprint::sha256_hex(b"root-only source mismatch");
    assert_ne!(hash, mismatch);
    for member in &mut input.root.evidence.katana_tree {
        if member.source_path == path {
            member.evidence.sha256 = mismatch.clone();
        }
    }
    for probe in &mut input.profile_probes {
        let entry = probe
            .source_tree
            .iter_mut()
            .find(|e| e.path.ends_with(path))
            .ok_or("root-only profile member missing")?;
        entry.sha256 = mismatch.clone();
    }
    recompute(&mut input);
    rebind_parent(&mut source, &input);
    let changed = reseal(&positive, input.clone())?;
    super::super::admission_witness::validate(&changed, &source, Some(&input), None)?;
    assert!(matches!(
        super::super::admission_witness::validate(&changed, &source, Some(&input), Some(&sdk)),
        Err(error) if error == format!("capture witness SDK root source differs: {path}")
    ));
    assert!(!fixture.root.join("not-published").exists());
    std::fs::remove_dir_all(fixture.root).map_err(|e| e.to_string())
}

#[test]
fn absent_verified_capture_stays_explicit_and_cannot_issue_core_records() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let f = OpenFixture::load(&context)?;
    let c = captured(&f.binding.semantic_memberships)?;
    assert!(matches!(&c.workspace_admissions.capture_witness,
        super::super::admission_witness::CaptureWitnessEvidence::NotCaptured { reason } if reason == "verified_capture_input_unavailable"));
    assert!(c.workspace_admissions.core_records.is_empty());
    assert!(
        c.open_obligations
            .iter()
            .any(|s| s == "canonical_core_admission_incomplete")
    );
    Ok(())
}
