use super::admission::{assert_rejection, rebind_parent};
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
            mutate_tree(&mut changed, root_tree, mutation);
            recompute(&mut changed);
            let mut parent = source.clone();
            rebind_parent(&mut parent, &changed);
            let expected = expected_tree_error(input, root_tree, mutation)?;
            assert_rejection(&witness, changed, &parent, &expected)?;
        }
    }
    for mutation in ["missing", "duplicate", "reorder"] {
        let mut changed = input.clone();
        mutate_profiles(&mut changed, mutation);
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

pub(super) fn recompute(input: &mut SourceClosureInput) {
    input.root.katana_tree_fingerprint =
        KatanaTreeEvidence::set_fingerprint(&input.root.evidence.katana_tree);
    for probe in &mut input.profile_probes {
        probe.source_tree_fingerprint =
            EvidenceRef::profile_tree_fingerprint(&probe.id, &probe.source_tree);
        probe.fingerprint = probe.identity_fingerprint();
    }
    input.root.release_profile_matrix_fingerprint = input.matrix_fingerprint();
}

fn mutate_tree(input: &mut SourceClosureInput, root_tree: bool, mutation: &str) {
    if root_tree {
        mutate_entries(&mut input.root.evidence.katana_tree, mutation);
    } else {
        mutate_entries(&mut input.profile_probes[0].source_tree, mutation);
    }
}

fn mutate_entries<T: Clone>(values: &mut Vec<T>, mutation: &str) {
    assert!(values.len() >= 2);
    match mutation {
        "missing" => {
            values.pop();
        }
        "duplicate" => values.push(values[0].clone()),
        _ => values.swap(0, 1),
    }
}

fn mutate_profiles(input: &mut SourceClosureInput, mutation: &str) {
    match mutation {
        "missing" => {
            input.profile_probes.pop();
        }
        "duplicate" => input.profile_probes.push(input.profile_probes[0].clone()),
        _ => input.profile_probes.swap(0, 1),
    }
}

fn expected_tree_error(
    input: &SourceClosureInput,
    root_tree: bool,
    mutation: &str,
) -> Result<String, String> {
    if root_tree && mutation == "missing" {
        let path = input
            .root
            .evidence
            .katana_tree
            .last()
            .ok_or("root member missing")?
            .source_path
            .clone();
        return Ok(format!(
            "capture witness closure source missing or mismatched: {path}"
        ));
    }
    Ok(match (root_tree, mutation) {
        (true, _) => "capture witness root tree order or fingerprint mismatch",
        (false, "missing") => "capture witness profile tree differs from full root source set",
        (false, _) => "capture witness profile source tree order or fingerprint mismatch",
    }
    .into())
}
